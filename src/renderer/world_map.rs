//! Interactive Global Archipelago World Map renderer (`WORLD -> SPOTS`).
//!
//! Renders the verified `340x99` `scenery_world_map` base atlas sprite with smooth horizontal
//! camera auto-panning, live animated waterfall/lighthouse/waves, an anchored vintage sailing
//! ship tracking the player's current biome, multi-layer volumetric translucent pixel clouds
//! (strictly preserving hard binary window alpha `0`/`255` via `blend_opaque_pixel`), crisp
//! interactive fishing-spot pins, vintage nautical compass rose, and a floating wooden Spot
//! Detail Drawer upon clicking any pin.

use crate::assets::AssetBank;
use crate::core::biome::{BiomeAccess, BiomeId};
use crate::core::i18n;
use crate::core::state::GameState;
use crate::renderer::ui::{draw_button, draw_text_wrapped_nlines, HitRect, UiAction};
use crate::renderer::{font, palette, Framebuffer};

pub const MAP_X: i32 = 10;
pub const MAP_Y: i32 = 42;
pub const MAP_W: i32 = 340;
pub const MAP_H: i32 = 99;
pub const DRAWER_X: i32 = 178;
pub const DRAWER_Y: i32 = 43;
pub const DRAWER_W: i32 = 171;
pub const DRAWER_H: i32 = 97;
pub const PAN_WHEN_DRAWER_OPEN: f32 = -38.0;
pub const PAN_WHEN_EAST_DRAWER_OPEN: f32 = -142.0;

#[inline]
fn rgb(rgba: [u8; 4]) -> [u8; 3] {
    [rgba[0], rgba[1], rgba[2]]
}

#[inline]
fn put_clipped(fb: &mut Framebuffer, x: i32, y: i32, rgba: [u8; 4]) {
    if x >= MAP_X && x < MAP_X + MAP_W && y >= MAP_Y && y < MAP_Y + MAP_H {
        fb.put_pixel(x, y, rgba);
    }
}

#[inline]
fn blend_clipped(fb: &mut Framebuffer, x: i32, y: i32, tint: [u8; 3], alpha: f32) {
    if x >= MAP_X && x < MAP_X + MAP_W && y >= MAP_Y && y < MAP_Y + MAP_H {
        fb.blend_opaque_pixel(x, y, tint, alpha);
    }
}

fn fill_rect_clipped(fb: &mut Framebuffer, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
    let x0 = x.max(MAP_X);
    let y0 = y.max(MAP_Y);
    let x1 = (x + w).min(MAP_X + MAP_W);
    let y1 = (y + h).min(MAP_Y + MAP_H);
    for yy in y0..y1 {
        for xx in x0..x1 {
            fb.put_pixel(xx, yy, rgba);
        }
    }
}

// =============================================================================
// CRISP MINI 5PX ATLAS PIXEL FONT (variable width for clean N / M / W labels)
// =============================================================================

fn mini_glyph(ch: char) -> (&'static [&'static str; 5], i32) {
    match ch.to_ascii_uppercase() {
        'A' => (&["010", "101", "111", "101", "101"], 3),
        'B' => (&["110", "101", "110", "101", "110"], 3),
        'C' => (&["011", "100", "100", "100", "011"], 3),
        'D' => (&["110", "101", "101", "101", "110"], 3),
        'E' => (&["111", "100", "110", "100", "111"], 3),
        'F' => (&["111", "100", "110", "100", "100"], 3),
        'G' => (&["011", "100", "101", "101", "011"], 3),
        'H' => (&["101", "101", "111", "101", "101"], 3),
        'I' => (&["111", "010", "010", "010", "111"], 3),
        'J' => (&["001", "001", "001", "101", "010"], 3),
        'K' => (&["101", "101", "110", "101", "101"], 3),
        'L' => (&["100", "100", "100", "100", "111"], 3),
        'M' => (&["10001", "11011", "10101", "10001", "10001"], 5),
        'N' => (&["1001", "1101", "1011", "1001", "1001"], 4),
        'O' => (&["010", "101", "101", "101", "010"], 3),
        'P' => (&["110", "101", "110", "100", "100"], 3),
        'Q' => (&["010", "101", "101", "111", "001"], 3),
        'R' => (&["110", "101", "110", "101", "101"], 3),
        'S' => (&["011", "100", "010", "001", "110"], 3),
        'T' => (&["111", "010", "010", "010", "010"], 3),
        'U' => (&["101", "101", "101", "101", "111"], 3),
        'V' => (&["101", "101", "101", "101", "010"], 3),
        'W' => (&["10001", "10001", "10101", "11011", "10001"], 5),
        'X' => (&["101", "101", "010", "101", "101"], 3),
        'Y' => (&["101", "101", "010", "010", "010"], 3),
        'Z' => (&["111", "001", "010", "100", "111"], 3),
        '0' => (&["111", "101", "101", "101", "111"], 3),
        '1' => (&["010", "110", "010", "010", "111"], 3),
        '2' => (&["110", "001", "010", "100", "111"], 3),
        '3' => (&["110", "001", "010", "001", "110"], 3),
        '4' => (&["101", "101", "111", "001", "001"], 3),
        '5' => (&["111", "100", "110", "001", "110"], 3),
        '6' => (&["011", "100", "111", "101", "111"], 3),
        '7' => (&["111", "001", "010", "010", "010"], 3),
        '8' => (&["111", "101", "111", "101", "111"], 3),
        '9' => (&["111", "101", "111", "001", "110"], 3),
        '?' => (&["110", "001", "010", "000", "010"], 3),
        '/' => (&["001", "001", "010", "100", "100"], 3),
        ':' => (&["000", "010", "000", "010", "000"], 3),
        '!' => (&["010", "010", "010", "000", "010"], 3),
        '-' => (&["000", "000", "111", "000", "000"], 3),
        '+' => (&["000", "010", "111", "010", "000"], 3),
        '.' => (&["000", "000", "000", "000", "010"], 3),
        _ => (&["00", "00", "00", "00", "00"], 2),
    }
}

fn mini_text_w(text: &str) -> i32 {
    if text.is_empty() {
        return 0;
    }
    let mut w = 0;
    for ch in text.chars() {
        let (_, gw) = mini_glyph(ch);
        w += gw + 1;
    }
    (w - 1).max(0)
}

fn draw_mini_text(
    fb: &mut Framebuffer,
    x: i32,
    y: i32,
    text: &str,
    fg: [u8; 4],
    outline: Option<[u8; 4]>,
    clip_to_map: bool,
) {
    let mut cx = x;
    for ch in text.chars() {
        let (rows, gw) = mini_glyph(ch);
        if let Some(out) = outline {
            for (dy, row) in rows.iter().enumerate() {
                for (dx, b) in row.bytes().enumerate() {
                    if b == b'1' {
                        for oy in -1..=1 {
                            for ox in -1..=1 {
                                if ox != 0 || oy != 0 {
                                    let px = cx + dx as i32 + ox;
                                    let py = y + dy as i32 + oy;
                                    if clip_to_map {
                                        put_clipped(fb, px, py, out);
                                    } else {
                                        fb.put_pixel(px, py, out);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        for (dy, row) in rows.iter().enumerate() {
            for (dx, b) in row.bytes().enumerate() {
                if b == b'1' {
                    let px = cx + dx as i32;
                    let py = y + dy as i32;
                    if clip_to_map {
                        put_clipped(fb, px, py, fg);
                    } else {
                        fb.put_pixel(px, py, fg);
                    }
                }
            }
        }
        cx += gw + 1;
    }
}

// =============================================================================
// VOLUMETRIC TRANSLUCENT PIXEL CLOUDS (ZERO HEAP ALLOCATIONS!)
// =============================================================================

#[derive(Clone, Copy)]
struct CloudLobe {
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
}

const MAX_CLOUD_W: usize = 96;
const MAX_CLOUD_H: usize = 48;

#[allow(clippy::too_many_arguments)]
fn draw_sculpted_cloud(
    fb: &mut Framebuffer,
    lobes: &[CloudLobe],
    ox: f32,
    oy: f32,
    opacity: f32,
    shadow_offset: (i32, i32),
    shadow_alpha: f32,
    flat_bottom_y: Option<f32>,
    warm_tint: bool,
) {
    if lobes.is_empty() || opacity <= 0.0 {
        return;
    }

    let mut min_xf = f32::MAX;
    let mut max_xf = f32::MIN;
    let mut min_yf = f32::MAX;
    let mut max_yf = f32::MIN;
    for l in lobes {
        min_xf = min_xf.min(l.cx + ox - l.rx);
        max_xf = max_xf.max(l.cx + ox + l.rx);
        min_yf = min_yf.min(l.cy + oy - l.ry);
        max_yf = max_yf.max(l.cy + oy + l.ry);
    }

    let min_x = (min_xf.floor() as i32 - 2).max(MAP_X - 8);
    let max_x = (max_xf.ceil() as i32 + 2).min(MAP_X + MAP_W + 8);
    let min_y = (min_yf.floor() as i32 - 2).max(MAP_Y - 8);
    let max_y = (max_yf.ceil() as i32 + 2).min(MAP_Y + MAP_H + 8);

    let bw = (max_x - min_x + 1).clamp(0, MAX_CLOUD_W as i32) as usize;
    let bh = (max_y - min_y + 1).clamp(0, MAX_CLOUD_H as i32) as usize;
    if bw == 0 || bh == 0 {
        return;
    }

    // Stack-allocated silhouette + volumetric tone buffer (0 heap allocs)
    let mut tier = [0u8; MAX_CLOUD_W * MAX_CLOUD_H];

    // 1. Unified cloud mask with optional gently undulating flat cumulus base
    for gy in 0..bh {
        let yy = (min_y + gy as i32) as f32;
        for gx in 0..bw {
            let xx = (min_x + gx as i32) as f32;
            if let Some(fby) = flat_bottom_y {
                let fby_s = fby + oy;
                let undul = (xx * 0.24).sin() * 1.0 + (xx * 0.48).cos() * 0.5;
                if yy > fby_s + undul {
                    continue;
                }
            }
            for l in lobes {
                let dx = (xx - (l.cx + ox)) / l.rx.max(1.0);
                let dy = (yy - (l.cy + oy)) / l.ry.max(1.0);
                if dx * dx + dy * dy <= 1.0 {
                    tier[gy * bw + gx] = 2;
                    break;
                }
            }
        }
    }

    // 2. Soft translucent cast shadow on ocean/terrain below floating clouds
    if shadow_alpha > 0.0 {
        let sh_rgb = rgb(palette::RIVER_DEEP);
        let a = shadow_alpha * opacity;
        for gy in 0..bh {
            let ty = min_y + gy as i32 + shadow_offset.1;
            if ty < MAP_Y || ty >= MAP_Y + MAP_H {
                continue;
            }
            for gx in 0..bw {
                if tier[gy * bw + gx] != 0 {
                    let tx = min_x + gx as i32 + shadow_offset.0;
                    blend_clipped(fb, tx, ty, sh_rgb, a);
                }
            }
        }
    }

    // 3. Painter's-order dome shading (top-back to bottom-front, max 12 lobes on stack)
    let mut order = [0usize; 12];
    let n = lobes.len().min(12);
    for i in 0..n {
        order[i] = i;
    }
    for i in 1..n {
        let mut j = i;
        while j > 0 {
            let a = lobes[order[j - 1]];
            let b = lobes[order[j]];
            if b.cy < a.cy || ((b.cy - a.cy).abs() < 0.01 && b.rx > a.rx) {
                order.swap(j - 1, j);
                j -= 1;
            } else {
                break;
            }
        }
    }

    for &idx in &order[..n] {
        let l = lobes[idx];
        let lcx = l.cx + ox;
        let lcy = l.cy + oy;
        let gx0 = ((lcx - l.rx - 1.0).floor() as i32 - min_x).clamp(0, bw as i32 - 1) as usize;
        let gx1 = ((lcx + l.rx + 1.0).ceil() as i32 - min_x).clamp(0, bw as i32 - 1) as usize;
        let gy0 = ((lcy - l.ry - 1.0).floor() as i32 - min_y).clamp(0, bh as i32 - 1) as usize;
        let gy1 = ((lcy + l.ry + 1.0).ceil() as i32 - min_y).clamp(0, bh as i32 - 1) as usize;

        for gy in gy0..=gy1 {
            let yy = (min_y + gy as i32) as f32;
            let dy = (yy - lcy) / l.ry.max(1.0);
            for gx in gx0..=gx1 {
                let cell = gy * bw + gx;
                if tier[cell] == 0 {
                    continue;
                }
                let xx = (min_x + gx as i32) as f32;
                let dx = (xx - lcx) / l.rx.max(1.0);
                if dx * dx + dy * dy > 1.0 {
                    continue;
                }
                let light = -0.55 * dx - 0.85 * dy;
                tier[cell] = if light > 0.35 {
                    4
                } else if light > -0.15 {
                    3
                } else if light > -0.58 {
                    2
                } else {
                    1
                };
            }
        }
    }

    // 4. Composite volumetric cloud body onto opaque pixels with soft misty outer rim
    let col_crest = rgb(palette::CREAM_PAPER);
    let col_lit = if warm_tint {
        rgb(palette::CREAM_PAPER)
    } else {
        rgb(palette::WATER_FOAM)
    };
    let col_mid = rgb(palette::WATER_FOAM);
    let col_belly = rgb(palette::RIVER_SHALLOW);

    for gy in 0..bh {
        let yy = min_y + gy as i32;
        if yy < MAP_Y || yy >= MAP_Y + MAP_H {
            continue;
        }
        for gx in 0..bw {
            let t = tier[gy * bw + gx];
            if t == 0 {
                continue;
            }
            let xx = min_x + gx as i32;
            if xx < MAP_X || xx >= MAP_X + MAP_W {
                continue;
            }
            let top1 = gy == 0 || tier[(gy - 1) * bw + gx] == 0;
            let bot1 = gy + 1 >= bh || tier[(gy + 1) * bw + gx] == 0;
            let bot2 = gy + 2 >= bh || tier[(gy + 2) * bw + gx] == 0;
            let left1 = gx == 0 || tier[gy * bw + (gx - 1)] == 0;
            let right1 = gx + 1 >= bw || tier[gy * bw + (gx + 1)] == 0;

            let (col, a) = if bot1 {
                (
                    if !warm_tint || t <= 2 { col_belly } else { col_mid },
                    opacity * 0.68,
                )
            } else if bot2 && t <= 2 {
                (if t == 1 { col_belly } else { col_mid }, opacity * 0.88)
            } else if top1 {
                (col_crest, opacity * 0.86)
            } else if left1 || right1 {
                (if left1 { col_crest } else { col_mid }, opacity * 0.72)
            } else {
                let c = match t {
                    4 => col_crest,
                    3 => col_lit,
                    2 => col_mid,
                    _ => col_belly,
                };
                (c, opacity)
            };

            fb.blend_opaque_pixel(xx, yy, col, a);
        }
    }
}

fn draw_wispy_streak(fb: &mut Framebuffer, x: i32, y: i32, length: i32, opacity: f32) {
    let cream = rgb(palette::CREAM_PAPER);
    let foam = rgb(palette::WATER_FOAM);
    let denom = (length - 1).max(1) as f32;
    for i in 0..length {
        let xx = x + i;
        let t = i as f32 / denom;
        let env = (t * std::f32::consts::PI).sin();
        let a = opacity * (0.30 + 0.70 * env);
        blend_clipped(fb, xx, y, cream, a);
        if t > 0.18 && t < 0.88 {
            blend_clipped(fb, xx + 2, y + 1, foam, a * 0.65);
        }
        if t > 0.30 && t < 0.65 {
            blend_clipped(fb, xx, y - 1, cream, a * 0.75);
        }
    }
}

// =============================================================================
// ROUTES, SHIP, PINS & VINTAGE NAUTICAL HUD
// =============================================================================

fn draw_dotted_route(
    fb: &mut Framebuffer,
    pts: &[(i32, i32)],
    ox: i32,
    oy: i32,
    highlight: bool,
    land: bool,
    anim_phase: usize,
) {
    let mut step_idx = 0usize;
    for seg in pts.windows(2) {
        let (x0, y0) = seg[0];
        let (x1, y1) = seg[1];
        let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for s in 0..=steps {
            let t = s as f32 / steps as f32;
            let px = ox + (x0 as f32 + (x1 - x0) as f32 * t).round() as i32;
            let py = oy + (y0 as f32 + (y1 - y0) as f32 * t).round() as i32;
            let k = (step_idx + anim_phase) % 4;
            if k == 0 || k == 1 {
                if highlight {
                    put_clipped(fb, px, py + 1, palette::BARK_DARK);
                    put_clipped(
                        fb,
                        px,
                        py,
                        if k == 0 {
                            palette::HONEY_GLOW
                        } else {
                            palette::AMBER_GOLD
                        },
                    );
                } else if land {
                    put_clipped(
                        fb,
                        px,
                        py,
                        if k == 0 {
                            palette::CREAM_PAPER
                        } else {
                            palette::PARCHMENT_MID
                        },
                    );
                } else {
                    put_clipped(fb, px, py, palette::WATER_FOAM);
                }
            }
            step_idx += 1;
        }
    }
}

fn draw_vintage_ship(fb: &mut Framebuffer, x: i32, y: i32) {
    for dx in -5..=5 {
        if dx != -2 && dx != 2 {
            put_clipped(fb, x + dx, y + 2, palette::WATER_FOAM);
        }
    }
    for dx in -3..=3 {
        put_clipped(fb, x + dx, y + 3, palette::RIVER_SHALLOW);
        put_clipped(fb, x + dx, y, palette::OAK_WARM);
        put_clipped(fb, x + dx, y + 1, palette::BARK_DARK);
    }
    put_clipped(fb, x - 4, y, palette::BARK_DARK);
    put_clipped(fb, x + 4, y - 1, palette::BARK_DARK);
    for dy in 1..=5 {
        put_clipped(fb, x - 1, y - dy, palette::BARK_DARK);
    }
    for dy in 1..=4 {
        put_clipped(fb, x + 2, y - dy, palette::BARK_DARK);
    }
    for &(dy, w) in &[(1, 2), (2, 3), (3, 2), (4, 1)] {
        for dx in 0..w {
            put_clipped(fb, x - 1 + dx, y - dy, palette::CREAM_PAPER);
        }
    }
    for &(dy, w) in &[(1, 2), (2, 2), (3, 1)] {
        for dx in 0..w {
            put_clipped(fb, x + 2 + dx, y - dy, palette::PARCHMENT_MID);
        }
    }
    put_clipped(fb, x - 2, y - 5, palette::CORAL_FISH);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PinStyle {
    Here,
    Selected,
    Open,
    Locked,
}

#[allow(clippy::too_many_arguments)]
fn draw_spot_pin(
    fb: &mut Framebuffer,
    cx: i32,
    cy: i32,
    label: &str,
    style: PinStyle,
    pulse: f32,
    hit_max_x: i32,
    action: UiAction,
    hits: &mut Vec<HitRect>,
) {
    // Soft bob on active/selected pin
    let bob = if matches!(style, PinStyle::Here | PinStyle::Selected) && pulse > 0.45 {
        -1
    } else {
        0
    };
    let py_tip = cy + bob;

    // Animated ring beneath active/selected pin
    if matches!(style, PinStyle::Here | PinStyle::Selected) {
        let ring_col = if style == PinStyle::Here {
            palette::SPROUT_TIP
        } else {
            palette::HONEY_GLOW
        };
        let rx_rad = 6.2 + pulse * 1.1;
        let ry_rad = 3.0 + pulse * 0.5;
        for step in 0..15 {
            let ang = (step as f32) * (std::f32::consts::TAU / 15.0);
            let rx = cx + (ang.cos() * rx_rad).round() as i32;
            let ry = cy + 1 + (ang.sin() * ry_rad).round() as i32;
            put_clipped(fb, rx, ry, ring_col);
        }
    }

    // Ground anchor dot
    for dx in -2..=2 {
        put_clipped(fb, cx + dx, cy + 1, palette::BARK_DARK);
    }
    put_clipped(
        fb,
        cx,
        cy + 1,
        match style {
            PinStyle::Selected => palette::HONEY_GLOW,
            PinStyle::Here => palette::SPROUT_TIP,
            _ => palette::WATER_FOAM,
        },
    );

    let (fill_hi, fill_mid, fill_lo) = match style {
        PinStyle::Here => (palette::SPROUT_TIP, palette::SAGE_LEAF, palette::PINE_BASE),
        PinStyle::Selected => (palette::HONEY_GLOW, palette::AMBER_GOLD, palette::OAK_WARM),
        PinStyle::Locked => (
            palette::CREAM_PAPER,
            palette::PARCHMENT_MID,
            palette::MUTED_STONE,
        ),
        PinStyle::Open => (palette::PEACH_SKIN, palette::CORAL_FISH, palette::TERRACOTTA),
    };

    let pin_rows: [(i32, i32); 8] = [
        (-8, 2),
        (-7, 3),
        (-6, 3),
        (-5, 3),
        (-4, 2),
        (-3, 2),
        (-2, 1),
        (-1, 0),
    ];
    for &(dy, r) in &pin_rows {
        for dx in -(r + 1)..=(r + 1) {
            put_clipped(fb, cx + dx, py_tip + dy, palette::BARK_DARK);
        }
    }
    put_clipped(fb, cx, py_tip, palette::BARK_DARK);
    for dx in -2..=2 {
        put_clipped(fb, cx + dx, py_tip - 9, palette::BARK_DARK);
    }

    for &(dy, r) in &pin_rows {
        for dx in -r..=r {
            let col = if dy <= -7 && dx <= 0 {
                fill_hi
            } else if dy >= -3 || dx >= r {
                fill_lo
            } else {
                fill_mid
            };
            put_clipped(fb, cx + dx, py_tip + dy, col);
        }
    }

    // Inner glyph
    if style == PinStyle::Locked {
        put_clipped(fb, cx - 1, py_tip - 7, palette::BARK_DARK);
        put_clipped(fb, cx, py_tip - 7, palette::BARK_DARK);
        put_clipped(fb, cx + 1, py_tip - 6, palette::BARK_DARK);
        put_clipped(fb, cx, py_tip - 5, palette::BARK_DARK);
        put_clipped(fb, cx, py_tip - 3, palette::BARK_DARK);
    } else {
        put_clipped(fb, cx - 1, py_tip - 6, palette::CREAM_PAPER);
        put_clipped(fb, cx + 1, py_tip - 6, palette::CREAM_PAPER);
        put_clipped(fb, cx, py_tip - 7, palette::CREAM_PAPER);
        put_clipped(fb, cx, py_tip - 5, palette::CREAM_PAPER);
        put_clipped(
            fb,
            cx,
            py_tip - 6,
            match style {
                PinStyle::Here => palette::PINE_BASE,
                PinStyle::Selected => palette::TERRACOTTA,
                _ => palette::RIVER_MID,
            },
        );
    }

    // Compact label pill beneath pin
    let tw = mini_text_w(label);
    let pw = tw + 6;
    let ph = 9;
    let px = (cx - pw / 2).clamp(MAP_X + 3, MAP_X + MAP_W - pw - 3);
    let py = (cy + 3).clamp(MAP_Y + 3, MAP_Y + MAP_H - ph - 3);

    let (bg, fg) = match style {
        PinStyle::Here => (palette::PINE_BASE, palette::CREAM_PAPER),
        PinStyle::Selected => (palette::HONEY_GLOW, palette::BARK_DARK),
        PinStyle::Locked => (palette::DENIM_COZY, palette::CREAM_PAPER),
        PinStyle::Open => (palette::CREAM_PAPER, palette::BARK_DARK),
    };

    fill_rect_clipped(fb, px + 1, py + 1, pw, ph, palette::RIVER_DEEP);
    fill_rect_clipped(fb, px, py, pw, ph, palette::BARK_DARK);
    fill_rect_clipped(fb, px + 1, py + 1, pw - 2, ph - 2, bg);
    draw_mini_text(fb, px + 3, py + 2, label, fg, None, true);

    // Push generous clickable hitbox covering pin + label pill (clamped strictly left of drawer!)
    let hx0 = px.min(cx - 7).max(MAP_X);
    let hy0 = (py_tip - 10).max(MAP_Y);
    let hx1 = (px + pw).max(cx + 8).min(hit_max_x);
    let hy1 = (py + ph + 1).min(MAP_Y + MAP_H);
    if hx1 > hx0 && hy1 > hy0 {
        hits.push(HitRect::new(hx0, hy0, hx1 - hx0, hy1 - hy0, action));
    }
}

fn draw_vintage_compass_rose(fb: &mut Framebuffer, cx: i32, cy: i32, north_lbl: &str) {
    for dy in -8..=8 {
        for dx in -8..=8 {
            let d = ((dx * dx + dy * dy) as f32).sqrt();
            if (6.2..=7.6).contains(&d) {
                put_clipped(fb, cx + dx, cy + dy, palette::BARK_DARK);
            } else if (4.8..6.2).contains(&d) {
                put_clipped(fb, cx + dx, cy + dy, palette::CEDAR_BASE);
            } else if d < 4.8 {
                put_clipped(fb, cx + dx, cy + dy, palette::RIVER_MID);
            }
        }
    }
    for deg in (25..115).step_by(10) {
        let rad = (deg as f32).to_radians();
        put_clipped(
            fb,
            cx + (rad.cos() * 9.0).round() as i32,
            cy + (rad.sin() * 9.0).round() as i32,
            palette::WATER_FOAM,
        );
    }
    for i in 1..=5 {
        let col = if i <= 3 {
            palette::PARCHMENT_MID
        } else {
            palette::BARK_DARK
        };
        for &(sx, sy) in &[(-1, -1), (1, -1), (-1, 1), (1, 1)] {
            put_clipped(fb, cx + sx * i, cy + sy * i, col);
        }
    }
    for i in 1..=8 {
        put_clipped(
            fb,
            cx,
            cy - i,
            if i <= 5 {
                palette::HONEY_GLOW
            } else {
                palette::AMBER_GOLD
            },
        );
        let other = if i <= 5 {
            palette::CREAM_PAPER
        } else {
            palette::PARCHMENT_MID
        };
        put_clipped(fb, cx, cy + i, other);
        put_clipped(fb, cx - i, cy, other);
        put_clipped(fb, cx + i, cy, other);
        if i <= 4 {
            put_clipped(fb, cx - 1, cy - i, palette::BARK_DARK);
            put_clipped(fb, cx + 1, cy + i, palette::BARK_DARK);
            put_clipped(fb, cx - i, cy + 1, palette::BARK_DARK);
            put_clipped(fb, cx + i, cy - 1, palette::BARK_DARK);
        }
    }
    put_clipped(fb, cx, cy, palette::BARK_DARK);
    let nw = mini_text_w(north_lbl);
    draw_mini_text(
        fb,
        cx - nw / 2,
        cy - 15,
        north_lbl,
        palette::CREAM_PAPER,
        Some(palette::BARK_DARK),
        true,
    );
}

// =============================================================================
// MAIN ENTRY POINT: `WORLD -> SPOTS` INTERACTIVE ARCHIPELAGO MAP + FLOATING CARD
// =============================================================================

pub fn render_world_spots_map(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    s: &'static i18n::Strings,
    hits: &mut Vec<HitRect>,
) {
    let active_biome = state.active_biome();
    let selected_biome = state.world_selected_biome;
    let card_open = state.world_map_card_open;
    let pan_x = state.world_map_pan_x.round() as i32;
    let ox = MAP_X + pan_x;
    let oy = MAP_Y;
    let t = state.anim_time as f32;

    // 1. Base ocean backdrop + clipped `scenery_world_map` sprite (340x99)
    fb.fill_rect(MAP_X, MAP_Y, MAP_W, MAP_H, palette::RIVER_MID);
    let map_sheet = assets.get("scenery_world_map");
    for fy in 0..map_sheet.frame_height {
        let py = oy + fy as i32;
        if py < MAP_Y || py >= MAP_Y + MAP_H {
            continue;
        }
        for fx in 0..map_sheet.frame_width {
            let px = ox + fx as i32;
            if px < MAP_X || px >= MAP_X + MAP_W {
                continue;
            }
            let col = map_sheet.pixel_in_frame(0, fx, fy);
            if col[3] != 0 {
                fb.put_pixel(px, py, col);
            }
        }
    }

    // 2. Live animated details on the map (waterfall shimmer, lighthouse beacon, ocean glints)
    let wf_phase = (t * 6.0) as i32;
    for wy in 21..=33 {
        let c1 = if (wy - wf_phase).rem_euclid(3) == 0 {
            palette::CREAM_PAPER
        } else {
            palette::WATER_FOAM
        };
        let c2 = if (wy - wf_phase + 1).rem_euclid(3) == 0 {
            palette::WATER_FOAM
        } else {
            palette::RIVER_SHALLOW
        };
        put_clipped(fb, ox + 157, oy + wy, c1);
        put_clipped(fb, ox + 158, oy + wy, c2);
        if wy > 24 {
            put_clipped(fb, ox + 161, oy + wy, c1);
        }
    }

    // Subtle pulsing cape lighthouse beacon rays
    let beacon = ((t * 2.2).sin() * 0.5 + 0.5) as f32;
    if beacon > 0.30 {
        put_clipped(fb, ox + 30, oy + 59, palette::HONEY_GLOW);
        if beacon > 0.60 {
            put_clipped(fb, ox + 28, oy + 58, palette::CREAM_PAPER);
            put_clipped(fb, ox + 36, oy + 58, palette::HONEY_GLOW);
        }
    }

    // Gentle ocean wave glints
    const WAVES: [(i32, i32); 10] = [
        (24, 48),
        (44, 82),
        (82, 86),
        (112, 14),
        (218, 22),
        (246, 30),
        (248, 66),
        (236, 86),
        (16, 20),
        (222, 54),
    ];
    for (idx, &(wx, wy)) in WAVES.iter().enumerate() {
        let shimmer = ((t * 1.8 + idx as f32 * 0.9).sin() * 0.5 + 0.5) > 0.28;
        if shimmer {
            put_clipped(fb, ox + wx, oy + wy, palette::RIVER_SHALLOW);
            put_clipped(fb, ox + wx + 1, oy + wy, palette::WATER_FOAM);
            put_clipped(fb, ox + wx + 2, oy + wy, palette::RIVER_SHALLOW);
        }
    }

    // 3. Natural dotted routes connecting the 3 main-island spots + Eastern Frontier
    const ROUTE_RIVER_BAMBOO: [(i32, i32); 5] =
        [(91, 47), (108, 44), (128, 41), (148, 37), (170, 35)];
    const ROUTE_RIVER_CORAL: [(i32, i32); 5] =
        [(96, 54), (106, 66), (124, 70), (144, 68), (166, 67)];
    const ROUTE_BAMBOO_CORAL: [(i32, i32); 4] = [(178, 41), (186, 50), (184, 59), (176, 66)];
    const ROUTE_TO_EAST: [(i32, i32); 5] = [(208, 43), (224, 45), (242, 47), (264, 50), (288, 52)];
    const ROUTE_MAPLE_FROST: [(i32, i32); 4] = [(290, 50), (301, 41), (311, 33), (320, 26)];

    let route_hl = |a: BiomeId, b: BiomeId| -> bool {
        card_open
            && active_biome != selected_biome
            && ((active_biome == a && selected_biome == b)
                || (active_biome == b && selected_biome == a))
    };
    let anim_step = (t * 2.5) as usize;
    draw_dotted_route(
        fb,
        &ROUTE_RIVER_BAMBOO,
        ox,
        oy,
        route_hl(BiomeId::CozyRiverbank, BiomeId::BambooMistGorge),
        true,
        if route_hl(BiomeId::CozyRiverbank, BiomeId::BambooMistGorge) {
            anim_step
        } else {
            0
        },
    );
    draw_dotted_route(
        fb,
        &ROUTE_RIVER_CORAL,
        ox,
        oy,
        route_hl(BiomeId::CozyRiverbank, BiomeId::CoralCove),
        false,
        if route_hl(BiomeId::CozyRiverbank, BiomeId::CoralCove) {
            anim_step
        } else {
            0
        },
    );
    draw_dotted_route(
        fb,
        &ROUTE_BAMBOO_CORAL,
        ox,
        oy,
        route_hl(BiomeId::BambooMistGorge, BiomeId::CoralCove),
        false,
        if route_hl(BiomeId::BambooMistGorge, BiomeId::CoralCove) {
            anim_step
        } else {
            0
        },
    );
    let east_hl = card_open
        && active_biome != selected_biome
        && (matches!(active_biome, BiomeId::MapleVale | BiomeId::FrostpineValley)
            || matches!(selected_biome, BiomeId::MapleVale | BiomeId::FrostpineValley));
    draw_dotted_route(
        fb,
        &ROUTE_TO_EAST,
        ox,
        oy,
        east_hl,
        false,
        if east_hl { anim_step } else { 0 },
    );
    let frost_hl = card_open
        && active_biome != selected_biome
        && (active_biome == BiomeId::FrostpineValley || selected_biome == BiomeId::FrostpineValley);
    draw_dotted_route(
        fb,
        &ROUTE_MAPLE_FROST,
        ox,
        oy,
        frost_hl,
        true,
        if frost_hl { anim_step } else { 0 },
    );

    // 4. Vintage sailing ship anchored near the active biome (gently bobbing!)
    let ship_bob = if (t * 2.2).sin() > 0.35 { -1 } else { 0 };
    let (ship_x, ship_y) = match active_biome {
        BiomeId::CozyRiverbank => (102, 71),
        BiomeId::BambooMistGorge => (187, 48),
        BiomeId::CoralCove => (184, 57),
        BiomeId::MapleVale => (258, 56),
        BiomeId::FrostpineValley => (309, 36),
    };
    draw_vintage_ship(fb, ox + ship_x, oy + ship_y + ship_bob);

    // 5. ARTISTIC MULTI-LAYER VOLUMETRIC & TRANSLUCENT CLOUDS (V6 design, live gentle drift!)
    let ox_f = ox as f32;
    let oy_f = oy as f32;
    // Slow subtle wind drift so clouds breathe & glide without cluttering pins
    let drift_slow = (t * 0.65).sin() * 2.2;
    let drift_cirrus = (t * 0.90).sin() * 3.5;

    // 5a. Delicate translucent cirrus streaks
    draw_wispy_streak(fb, ox + 36 + drift_cirrus.round() as i32, oy + 13, 18, 0.42);
    draw_wispy_streak(fb, ox + 108 + (drift_cirrus * 0.7).round() as i32, oy + 17, 15, 0.38);
    draw_wispy_streak(fb, ox + 212 + drift_cirrus.round() as i32, oy + 13, 22, 0.45);
    draw_wispy_streak(fb, ox + 224 + (drift_cirrus * 0.8).round() as i32, oy + 17, 14, 0.34);
    draw_wispy_streak(fb, ox + 48 + (drift_cirrus * 0.6).round() as i32, oy + 86, 19, 0.40);
    draw_wispy_streak(fb, ox + 134 + (drift_cirrus * 0.5).round() as i32, oy + 91, 16, 0.36);
    draw_wispy_streak(fb, ox + 240 + drift_cirrus.round() as i32, oy + 82, 18, 0.42);

    // 5b. Hero billowing cumulus cloud banks + translucent mist skirts over Eastern Frontier (???)
    let east_breath = (t * 0.45).sin() * 1.4;
    const HERO_NE_CLOUD: [CloudLobe; 9] = [
        CloudLobe { cx: 276.0, cy: 19.0, rx: 8.5, ry: 4.5 },
        CloudLobe { cx: 286.0, cy: 16.0, rx: 10.5, ry: 6.5 },
        CloudLobe { cx: 299.0, cy: 13.0, rx: 12.5, ry: 8.5 },
        CloudLobe { cx: 313.0, cy: 10.0, rx: 14.0, ry: 9.5 },
        CloudLobe { cx: 326.0, cy: 14.0, rx: 13.5, ry: 9.0 },
        CloudLobe { cx: 336.0, cy: 20.0, rx: 12.0, ry: 8.5 },
        CloudLobe { cx: 292.0, cy: 22.0, rx: 9.5, ry: 5.5 },
        CloudLobe { cx: 308.0, cy: 21.0, rx: 11.5, ry: 6.5 },
        CloudLobe { cx: 323.0, cy: 23.0, rx: 11.0, ry: 6.5 },
    ];
    draw_sculpted_cloud(
        fb,
        &HERO_NE_CLOUD,
        ox_f + east_breath,
        oy_f,
        0.92,
        (2, 4),
        0.22,
        Some(26.5),
        true,
    );

    const HERO_NE_MIST: [CloudLobe; 4] = [
        CloudLobe { cx: 284.0, cy: 26.0, rx: 8.0, ry: 4.5 },
        CloudLobe { cx: 297.0, cy: 27.0, rx: 10.0, ry: 5.0 },
        CloudLobe { cx: 314.0, cy: 28.0, rx: 11.0, ry: 5.5 },
        CloudLobe { cx: 332.0, cy: 31.0, rx: 10.5, ry: 6.0 },
    ];
    draw_sculpted_cloud(
        fb,
        &HERO_NE_MIST,
        ox_f - east_breath * 0.7,
        oy_f,
        0.52,
        (0, 0),
        0.0,
        None,
        false,
    );

    const HERO_SE_CLOUD: [CloudLobe; 8] = [
        CloudLobe { cx: 278.0, cy: 76.0, rx: 5.0, ry: 3.2 },
        CloudLobe { cx: 294.0, cy: 75.0, rx: 9.5, ry: 5.5 },
        CloudLobe { cx: 307.0, cy: 71.0, rx: 12.0, ry: 7.5 },
        CloudLobe { cx: 321.0, cy: 67.0, rx: 14.5, ry: 9.5 },
        CloudLobe { cx: 334.0, cy: 57.0, rx: 14.0, ry: 11.0 },
        CloudLobe { cx: 335.0, cy: 73.0, rx: 14.5, ry: 9.5 },
        CloudLobe { cx: 314.0, cy: 80.0, rx: 13.0, ry: 6.5 },
        CloudLobe { cx: 299.0, cy: 82.0, rx: 10.5, ry: 5.5 },
    ];
    draw_sculpted_cloud(
        fb,
        &HERO_SE_CLOUD,
        ox_f - east_breath,
        oy_f,
        0.90,
        (2, 3),
        0.20,
        Some(84.5),
        true,
    );

    const HERO_MID_MIST: [CloudLobe; 3] = [
        CloudLobe { cx: 321.0, cy: 45.0, rx: 9.5, ry: 6.0 },
        CloudLobe { cx: 331.0, cy: 43.0, rx: 11.0, ry: 7.5 },
        CloudLobe { cx: 315.0, cy: 56.0, rx: 8.5, ry: 5.0 },
    ];
    draw_sculpted_cloud(
        fb,
        &HERO_MID_MIST,
        ox_f + east_breath * 0.6,
        oy_f,
        0.58,
        (1, 2),
        0.10,
        None,
        false,
    );

    // 5c. Floating varied medium & small cumulus clouds + baby puffs + soft sea shadows
    const STRAIT_CLOUD: [CloudLobe; 4] = [
        CloudLobe { cx: 226.0, cy: 21.0, rx: 5.5, ry: 3.0 },
        CloudLobe { cx: 233.0, cy: 18.0, rx: 7.2, ry: 4.8 },
        CloudLobe { cx: 241.0, cy: 19.0, rx: 6.0, ry: 3.8 },
        CloudLobe { cx: 247.0, cy: 21.0, rx: 4.5, ry: 2.5 },
    ];
    draw_sculpted_cloud(
        fb,
        &STRAIT_CLOUD,
        ox_f + drift_slow,
        oy_f,
        0.80,
        (2, 5),
        0.24,
        Some(22.5),
        true,
    );
    const STRAIT_BABY: [CloudLobe; 2] = [
        CloudLobe { cx: 215.0, cy: 22.0, rx: 3.4, ry: 2.3 },
        CloudLobe { cx: 218.0, cy: 23.0, rx: 2.5, ry: 1.8 },
    ];
    draw_sculpted_cloud(
        fb,
        &STRAIT_BABY,
        ox_f + drift_slow * 1.15,
        oy_f,
        0.68,
        (2, 4),
        0.18,
        Some(24.0),
        true,
    );

    const NORTH_MIST: [CloudLobe; 3] = [
        CloudLobe { cx: 117.0, cy: 22.0, rx: 6.5, ry: 3.5 },
        CloudLobe { cx: 125.0, cy: 20.0, rx: 7.5, ry: 4.2 },
        CloudLobe { cx: 134.0, cy: 22.0, rx: 6.0, ry: 3.2 },
    ];
    draw_sculpted_cloud(
        fb,
        &NORTH_MIST,
        ox_f + drift_slow * 0.65,
        oy_f,
        0.56,
        (1, 4),
        0.14,
        Some(24.0),
        false,
    );

    const WEST_CLOUD: [CloudLobe; 3] = [
        CloudLobe { cx: 24.0, cy: 38.0, rx: 4.5, ry: 2.6 },
        CloudLobe { cx: 30.0, cy: 35.0, rx: 6.2, ry: 4.2 },
        CloudLobe { cx: 36.0, cy: 37.0, rx: 5.0, ry: 3.0 },
    ];
    draw_sculpted_cloud(
        fb,
        &WEST_CLOUD,
        ox_f + drift_slow * 0.85,
        oy_f,
        0.76,
        (2, 5),
        0.22,
        Some(39.0),
        true,
    );
    const WEST_BABY: [CloudLobe; 1] = [CloudLobe { cx: 16.0, cy: 41.0, rx: 3.2, ry: 2.1 }];
    draw_sculpted_cloud(
        fb,
        &WEST_BABY,
        ox_f + drift_slow * 0.95,
        oy_f,
        0.60,
        (1, 4),
        0.16,
        None,
        true,
    );

    const SOUTH_CLOUD: [CloudLobe; 4] = [
        CloudLobe { cx: 72.0, cy: 85.0, rx: 6.5, ry: 3.2 },
        CloudLobe { cx: 80.0, cy: 82.0, rx: 8.2, ry: 4.8 },
        CloudLobe { cx: 89.0, cy: 84.0, rx: 6.8, ry: 3.6 },
        CloudLobe { cx: 96.0, cy: 86.0, rx: 4.8, ry: 2.4 },
    ];
    draw_sculpted_cloud(
        fb,
        &SOUTH_CLOUD,
        ox_f - drift_slow * 0.80,
        oy_f,
        0.74,
        (2, 4),
        0.22,
        Some(86.5),
        true,
    );

    const BAMBOO_PEAK_MIST: [CloudLobe; 2] = [
        CloudLobe { cx: 196.0, cy: 20.0, rx: 6.0, ry: 3.0 },
        CloudLobe { cx: 204.0, cy: 19.0, rx: 6.5, ry: 3.4 },
    ];
    draw_sculpted_cloud(
        fb,
        &BAMBOO_PEAK_MIST,
        ox_f + drift_slow * 0.50,
        oy_f,
        0.48,
        (0, 0),
        0.0,
        Some(21.5),
        false,
    );

    // 6. Clicking open ocean background while Spot Card is open closes the drawer!
    //    (Pushed BEFORE pins so pin hitboxes always win over background click.)
    let hit_max_x = if card_open { DRAWER_X } else { MAP_X + MAP_W };
    if card_open {
        hits.push(HitRect::new(
            MAP_X,
            MAP_Y,
            DRAWER_X - MAP_X,
            MAP_H,
            UiAction::CloseWorldSpotCard,
        ));
    }

    // 7. Interactive Fishing Spot Pins ON TOP of clouds (all 3 active spots on Codock Island + ??? frontier)
    let pulse = (t * 3.0).sin() * 0.5 + 0.5;
    let pin_style_for = |biome: BiomeId| -> PinStyle {
        if card_open && selected_biome == biome {
            PinStyle::Selected
        } else if active_biome == biome {
            PinStyle::Here
        } else if state.is_biome_unlocked(biome) {
            PinStyle::Open
        } else {
            PinStyle::Locked
        }
    };

    let spots: [(BiomeId, i32, i32); 5] = [
        (BiomeId::CozyRiverbank, 87, 46),
        (BiomeId::BambooMistGorge, 175, 34),
        (BiomeId::CoralCove, 173, 67),
        (BiomeId::MapleVale, 286, 53),
        (BiomeId::FrostpineValley, 320, 24),
    ];
    for (biome, bx, by) in spots {
        let lbl = biome.def().short_name(state.locale);
        draw_spot_pin(
            fb,
            ox + bx,
            oy + by,
            lbl,
            pin_style_for(biome),
            pulse,
            hit_max_x,
            UiAction::SelectWorldBiome(biome),
            hits,
        );
    }

    // 8. Screen-Space Map HUD (non-scrolling Title Banner, Vintage Compass Rose, Overview Hint, Frame)
    draw_vintage_compass_rose(fb, MAP_X + 15, MAP_Y + 81, s.world_compass_n);

    let tw = mini_text_w(s.world_map_title) + 8;
    fill_rect_clipped(fb, MAP_X + 4, MAP_Y + 4, tw, 11, palette::BARK_DARK);
    fill_rect_clipped(fb, MAP_X + 5, MAP_Y + 5, tw - 2, 9, palette::OAK_WARM);
    draw_mini_text(
        fb,
        MAP_X + 8,
        MAP_Y + 7,
        s.world_map_title,
        palette::CREAM_PAPER,
        None,
        true,
    );

    if !card_open {
        let hw = mini_text_w(s.world_map_hint) + 8;
        let hx = MAP_X + MAP_W - hw - 4;
        let hy = MAP_Y + MAP_H - 14;
        fill_rect_clipped(fb, hx, hy, hw, 10, palette::BARK_DARK);
        fill_rect_clipped(fb, hx + 1, hy + 1, hw - 2, 8, palette::CREAM_PAPER);
        draw_mini_text(
            fb,
            hx + 4,
            hy + 3,
            s.world_map_hint,
            palette::CEDAR_BASE,
            None,
            true,
        );
    }

    // Crisp 1px outer map viewport border
    fb.stroke_rect(MAP_X, MAP_Y, MAP_W, MAP_H, palette::BARK_DARK);

    // 9. Floating Wooden Spot Detail Drawer (slides/opens over right half when a pin is clicked!)
    if card_open {
        render_spot_detail_drawer(fb, assets, state, s, hits);
    }
}

fn render_spot_detail_drawer(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    s: &'static i18n::Strings,
    hits: &mut Vec<HitRect>,
) {
    let active_biome = state.active_biome();
    let selected_biome = state.world_selected_biome;
    let b = selected_biome.def();
    let is_here = active_biome == selected_biome;
    let unlocked = state.is_biome_unlocked(selected_biome);

    // Subtle dithered drop shadow left of drawer (strictly preserving binary alpha 255)
    for yy in (DRAWER_Y + 2)..(DRAWER_Y + DRAWER_H).min(MAP_Y + MAP_H) {
        for xx in (DRAWER_X - 3)..DRAWER_X {
            if (xx + yy) % 2 == 0 {
                fb.put_pixel(xx, yy, palette::RIVER_DEEP);
            }
        }
    }

    // Crisp wooden card frame
    fb.fill_rect(DRAWER_X, DRAWER_Y, DRAWER_W, DRAWER_H, palette::INK_PLUM);
    fb.fill_rect(
        DRAWER_X + 1,
        DRAWER_Y + 1,
        DRAWER_W - 2,
        DRAWER_H - 2,
        palette::CEDAR_BASE,
    );
    fb.fill_rect(
        DRAWER_X + 2,
        DRAWER_Y + 2,
        DRAWER_W - 4,
        DRAWER_H - 4,
        palette::PARCHMENT_MID,
    );

    // Close [X] button at top-right of drawer (x = 333..345, y = 47..58)
    let close_x = DRAWER_X + DRAWER_W - 15;
    let close_y = DRAWER_Y + 4;
    fb.fill_rect(close_x, close_y, 11, 11, palette::INK_PLUM);
    fb.fill_rect(close_x + 1, close_y + 1, 9, 9, palette::CORAL_FISH);
    draw_mini_text(
        fb,
        close_x + 4,
        close_y + 3,
        "X",
        palette::CREAM_PAPER,
        None,
        false,
    );
    hits.push(HitRect::new(
        close_x,
        close_y,
        11,
        11,
        UiAction::CloseWorldSpotCard,
    ));

    // Compact Access Badge pill right beside [X]
    let badge = if is_here {
        "HERE"
    } else {
        b.access_badge(state.locale)
    };
    let bw = (mini_text_w(badge) + 8).clamp(24, 42);
    let bx = close_x - bw - 2;
    fb.fill_rect(bx, close_y, bw, 11, palette::INK_PLUM);
    fb.fill_rect(
        bx + 1,
        close_y + 1,
        bw - 2,
        9,
        if is_here {
            palette::SAGE_LEAF
        } else {
            palette::SAND_HIGHLIGHT
        },
    );
    let btw = mini_text_w(badge);
    draw_mini_text(
        fb,
        bx + ((bw - btw) / 2).max(2),
        close_y + 3,
        badge,
        if is_here {
            palette::INK_PLUM
        } else {
            palette::RIVER_DEEP
        },
        None,
        false,
    );

    // Biome Title
    let ix = DRAWER_X + 6;
    font::draw_text_clipped(
        fb,
        ix,
        DRAWER_Y + 6,
        (bx - ix - 2).max(40),
        b.name(state.locale),
        palette::INK_PLUM,
    );

    // 2-line wrapped description
    draw_text_wrapped_nlines(
        fb,
        ix,
        DRAWER_Y + 17,
        DRAWER_W - 12,
        b.desc(state.locale),
        palette::BARK_DARK,
        2,
    );

    // Native Catches header + clickable [DEX >] button
    let native_fish = state.cfg.fish_for_biome(selected_biome.id());
    let disc = state.discovered_fish_in_biome(selected_biome);
    let tot = native_fish.len();
    let fish_hdr = format!("{} ({}/{})", s.native_fish_lbl, disc, tot);
    font::draw_text_clipped(fb, ix, DRAWER_Y + 37, 110, &fish_hdr, palette::CEDAR_BASE);
    draw_button(
        fb,
        DRAWER_X + DRAWER_W - 47,
        DRAWER_Y + 35,
        41,
        11,
        s.view_dex_btn,
        palette::DENIM_COZY,
        palette::CREAM_PAPER,
        hits,
        UiAction::OpenBiomeDex(selected_biome),
    );

    // Native Catches preview row (8 slots, 18x18 each -> clicking opens that biome's Fishpedia!)
    let max_slots = 8usize;
    let has_overflow = tot > max_slots;
    let fish_to_draw = if has_overflow {
        max_slots - 1
    } else {
        tot.min(max_slots)
    };

    for slot in 0..max_slots {
        let sx = DRAWER_X + 6 + (slot as i32) * 20;
        let sy = DRAWER_Y + 48;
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
            hits.push(HitRect::new(
                sx,
                sy,
                18,
                18,
                UiAction::OpenBiomeDex(selected_biome),
            ));
        } else if has_overflow && slot == max_slots - 1 {
            let extra = tot - fish_to_draw;
            fb.fill_rect(sx, sy, 18, 18, palette::SAND_HIGHLIGHT);
            fb.stroke_rect(sx, sy, 18, 18, palette::INK_PLUM);
            let lbl = format!("+{}", extra);
            let lw = font::measure_text(&lbl);
            font::draw_text(
                fb,
                sx + ((18 - lw) / 2).max(1),
                sy + 6,
                &lbl,
                palette::INK_PLUM,
            );
            hits.push(HitRect::new(
                sx,
                sy,
                18,
                18,
                UiAction::OpenBiomeDex(selected_biome),
            ));
        }
    }

    // Vibe / unlock requirement line
    let info_line = match b.access {
        BiomeAccess::StoryChapter { chapter } if !unlocked => match state.locale {
            i18n::Locale::En => format!("Finish Ch.{} in JOURNAL", chapter.saturating_sub(1)),
            i18n::Locale::Id => format!("Tamat Bab {} di JURNAL", chapter.saturating_sub(1)),
        },
        BiomeAccess::Unlockable {
            min_boat_level,
            min_unique_fish,
            coin_cost,
        } if !unlocked => format!(
            "Req: Boat Lv.{} | {}sp | {}C",
            min_boat_level, min_unique_fish, coin_cost
        ),
        BiomeAccess::DlcEntitlement { .. } if !unlocked => "Cosmetic Scenery Expansion".to_string(),
        _ => format!("Vibe: {}", b.vibe_tag(state.locale)),
    };
    font::draw_text_clipped(fb, ix, DRAWER_Y + 69, DRAWER_W - 12, &info_line, palette::BARK_DARK);

    // Bottom CTA button
    let btn_x = DRAWER_X + 6;
    let btn_y = DRAWER_Y + 78;
    let btn_w = DRAWER_W - 12;
    if is_here {
        fb.fill_rect(btn_x, btn_y, btn_w, 15, palette::SAND_HIGHLIGHT);
        fb.stroke_rect(btn_x, btn_y, btn_w, 15, palette::CEDAR_BASE);
        let tw = font::measure_text(s.current_spot_lbl);
        font::draw_text_clipped(
            fb,
            btn_x + ((btn_w - tw) / 2).max(2),
            btn_y + 4,
            btn_w - 4,
            s.current_spot_lbl,
            palette::PINE_BASE,
        );
    } else if unlocked {
        draw_button(
            fb,
            btn_x,
            btn_y,
            btn_w,
            15,
            s.sail_btn,
            palette::SAGE_LEAF,
            palette::INK_PLUM,
            hits,
            UiAction::SailBiome(selected_biome),
        );
    } else if matches!(b.access, BiomeAccess::StoryChapter { .. }) {
        draw_button(
            fb,
            btn_x,
            btn_y,
            btn_w,
            15,
            s.journal_open_btn,
            palette::AMBER_GOLD,
            palette::INK_PLUM,
            hits,
            UiAction::OpenJournal,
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
            btn_x,
            btn_y,
            btn_w,
            15,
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
        fb.fill_rect(btn_x, btn_y, btn_w, 15, palette::MUTED_STONE);
        fb.stroke_rect(btn_x, btn_y, btn_w, 15, palette::INK_PLUM);
        let tw = font::measure_text(s.locked_lbl);
        font::draw_text_clipped(
            fb,
            btn_x + ((btn_w - tw) / 2).max(2),
            btn_y + 4,
            btn_w - 4,
            s.locked_lbl,
            palette::CREAM_PAPER,
        );
    }
}
