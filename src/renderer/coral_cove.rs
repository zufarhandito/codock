//! Dedicated animated renderer for Biome 3: Coral Cove (*Teluk Karang*).
//!
//! Faithfully brings the approved Coral Cove V3 design to life with smooth 60fps
//! animations (gliding Manta Ray in deep ocean fog, swaying emerald kelp forest,
//! plump swimming reef fish, pulsing bioluminescent Reef Squid, scuttling Red Reef Crab,
//! rising pearl air bubbles, and Night seaside driftwood lantern + reef bioluminescence)
//! while strictly preserving hard binary window alpha (`0` or `255`).

use crate::assets::sprite::apply_time_tint;
use crate::assets::AssetBank;
use crate::core::state::TimeOfDay;
use crate::renderer::scene::{MIN_H, MIN_W};
use crate::renderer::Framebuffer;

const INK_PLUM: [u8; 3] = [0x24, 0x1F, 0x2B];
const DEEP_SLATE: [u8; 3] = [0x3B, 0x37, 0x49];
const BARK_DARK: [u8; 3] = [0x4E, 0x32, 0x28];
const CEDAR_BASE: [u8; 3] = [0x7A, 0x4E, 0x3B];
const OAK_WARM: [u8; 3] = [0xA9, 0x75, 0x53];
const SAND_HI: [u8; 3] = [0xD7, 0xAD, 0x82];
const PINE_BASE: [u8; 3] = [0x49, 0x73, 0x53];
const SAGE_LEAF: [u8; 3] = [0x79, 0xA3, 0x68];
const SPROUT_TIP: [u8; 3] = [0xB5, 0xCE, 0x84];
const RIVER_SHALLOW: [u8; 3] = [0x65, 0xA3, 0xB5];
const WATER_FOAM: [u8; 3] = [0xCB, 0xE3, 0xE6];
const CREAM_PAPER: [u8; 3] = [0xF4, 0xEB, 0xD9];
const PARCHMENT_MID: [u8; 3] = [0xDE, 0xC9, 0xA8];
const PEACH_SKIN: [u8; 3] = [0xEB, 0xB8, 0x96];
const TERRACOTTA: [u8; 3] = [0xC7, 0x68, 0x52];
const DENIM_COZY: [u8; 3] = [0x4C, 0x6B, 0x8A];
const CORAL_FISH: [u8; 3] = [0xE6, 0x7E, 0x5A];
const AMBER_GOLD: [u8; 3] = [0xF0, 0xB9, 0x54];
const HONEY_GLOW: [u8; 3] = [0xFF, 0xF0, 0xA6];

// Rich jewel-toned reef accents harmonized via underwater depth/coral color-math
const REEF_ROSE_HI: [u8; 3] = [0xFA, 0x72, 0x90];
const REEF_ROSE: [u8; 3] = [0xD6, 0x45, 0x74];
const REEF_PLUM: [u8; 3] = [0x76, 0x48, 0x8E];
const REEF_LAVENDER: [u8; 3] = [0xA4, 0x80, 0xCA];
const REEF_VIOLET: [u8; 3] = [0x50, 0x42, 0x7A];
const REEF_ORANGE_HI: [u8; 3] = [0xFF, 0xA2, 0x5E];
const REEF_ORANGE: [u8; 3] = [0xEE, 0x64, 0x4C];
const REEF_CYAN: [u8; 3] = [0x5C, 0xB8, 0xD6];
const REEF_CYAN_HI: [u8; 3] = [0x9C, 0xE2, 0xEC];
const KELP_BRIGHT: [u8; 3] = [0x82, 0xE4, 0x74];
const KELP_MID: [u8; 3] = [0x40, 0xAC, 0x62];
const KELP_DARK: [u8; 3] = [0x24, 0x6A, 0x4E];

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
fn tint_rgb(rgb: [u8; 3], tod: TimeOfDay) -> [u8; 3] {
    let c = apply_time_tint([rgb[0], rgb[1], rgb[2], 255], tod);
    [c[0], c[1], c[2]]
}

#[inline]
fn put_raw(fb: &mut Framebuffer, ox: i32, oy: i32, lx: i32, ly: i32, rgb: [u8; 3]) {
    if (0..MIN_W as i32).contains(&lx) && (0..MIN_H as i32).contains(&ly) {
        fb.put_pixel(ox + lx, oy + ly, [rgb[0], rgb[1], rgb[2], 255]);
    }
}

#[inline]
fn put_tinted(fb: &mut Framebuffer, ox: i32, oy: i32, lx: i32, ly: i32, rgb: [u8; 3], tod: TimeOfDay) {
    put_raw(fb, ox, oy, lx, ly, tint_rgb(rgb, tod));
}

#[inline]
pub fn cove_water_mask(lx: i32, ly: i32) -> bool {
    if !(43..87).contains(&ly) || !(3..177).contains(&lx) {
        return false;
    }
    let t = (ly as f32 - 43.0) / 44.0;
    let left_x = 15.0 - 9.0 * (t * std::f32::consts::PI * 0.55).sin() + 0.8 * (ly as f32 * 0.3).sin();
    let right_x =
        163.0 + 9.0 * (t * std::f32::consts::PI * 0.55).sin() + 0.8 * (ly as f32 * 0.28).cos();
    let fx = lx as f32;
    fx >= left_x && fx <= right_x
}

/// Render the full sunlit ocean canyon, deep underwater fog, gliding Manta Ray,
/// golden-sand pathway, super-abundant multi-layer left & right coral reef walls,
/// swaying kelp thicket, leaning coconut palm, and living animated reef creatures!
pub fn render_coral_cove_environment(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    ox: i32,
    oy: i32,
    tod: TimeOfDay,
    wind: f64,
    t: f64,
) {
    // 1. Deep Sunlit Turquoise-to-Navy Ocean Canyon Backdrop + Soft Sun Shafts
    draw_ocean_canyon_and_fog(fb, ox, oy, tod, t);

    // 2. Abundant Receding Misty Canyon Reef Walls + Gliding Manta Ray Silhouette
    draw_far_foggy_canyon_walls(fb, ox, oy, tod, t);

    // 3. Warm Sunlit Golden-Sand Canyon Pathway
    draw_sunlit_golden_sand_path(fb, ox, oy, tod);

    // 4. SUPER ABUNDANT Multi-Layer Coral Reef Walls on BOTH Left & Right Sides
    draw_left_lush_coral_wall(fb, ox, oy, tod, t);
    draw_right_seaside_cliff_and_lush_reef(fb, assets, ox, oy, tod, wind, t);

    // 5. Foreground Sand Treasures + Animated Living Marine Creatures!
    draw_giant_clam(fb, ox, oy, 74, 84, tod, t);
    // Animated Red Reef Crab scuttling sideways across the sunlit golden sand floor
    let crab_dx = ((t * 0.75).sin() * 6.0).round() as i32;
    let crab_step = ((t * 5.0) as usize) % 2;
    draw_reef_crab(fb, ox, oy, 95 + crab_dx, 82, tod, crab_step);
    draw_starfish(fb, ox, oy, 85, 84, REEF_ROSE_HI, tod);
    draw_starfish(fb, ox, oy, 105, 84, AMBER_GOLD, tod);

    // Plump glowing tropical reef fish gliding gently back & forth with smooth sine bobbing
    let fish1_phase = (t * 0.34).sin();
    let fish1_x = 43 + (fish1_phase * 7.0).round() as i32;
    let fish1_y = 51 + ((t * 1.4).sin() * 1.1).round() as i32;
    let fish1_flip = (t * 0.34).cos() >= 0.0;
    draw_plump_coral_fish(fb, ox, oy, fish1_x, fish1_y, fish1_flip, 0, tod);

    let fish2_phase = (t * 0.30 + 1.1).sin();
    let fish2_x = 55 + (fish2_phase * 8.0).round() as i32;
    let fish2_y = 49 + ((t * 1.2 + 0.9).sin() * 1.0).round() as i32;
    let fish2_flip = (t * 0.30 + 1.1).cos() >= 0.0;
    draw_plump_coral_fish(fb, ox, oy, fish2_x, fish2_y, fish2_flip, 0, tod);

    let fish3_phase = (t * 0.38 + 2.3).sin();
    let fish3_x = 96 + (fish3_phase * 9.0).round() as i32;
    let fish3_y = 56 + ((t * 1.5 + 1.7).sin() * 1.3).round() as i32;
    let fish3_flip = (t * 0.38 + 2.3).cos() >= 0.0;
    draw_plump_coral_fish(fb, ox, oy, fish3_x, fish3_y, fish3_flip, 1, tod);

    let fish4_phase = (t * 0.28 + 3.6).sin();
    let fish4_x = 107 + (fish4_phase * 7.0).round() as i32;
    let fish4_y = 63 + ((t * 1.3 + 2.5).sin() * 1.2).round() as i32;
    let fish4_flip = (t * 0.28 + 3.6).cos() >= 0.0;
    draw_plump_coral_fish(fb, ox, oy, fish4_x, fish4_y, fish4_flip, 2, tod);

    // Pulsing Reef Squid gently hovering in the sunlit turquoise mid-canyon
    let squid_x = 65 + ((t * 0.45).sin() * 3.0).round() as i32;
    let squid_y = 62 + ((t * 1.35).sin() * 2.2).round() as i32;
    let squid_pulse = ((t * 2.4) as usize) % 2;
    draw_reef_squid(fb, ox, oy, squid_x, squid_y, tod, squid_pulse);

    // 6. Luminous Waterline Foam, Tiny Schooling Reef Darts & Rising Pearl Bubbles
    draw_water_surface_and_tiny_life(fb, ox, oy, tod, t);
}

/// Render Coral Cove Night atmosphere: warm radial amber Seaside Driftwood Lantern glow
/// + gentle underwater bioluminescent halos around the pulsing Squid, Pearl Clam,
/// Sea Anemones, and hero Coral Fan. Strictly blends onto `alpha == 255` pixels only!
pub fn render_coral_cove_lighting(
    fb: &mut Framebuffer,
    ox: i32,
    oy: i32,
    tod: TimeOfDay,
    t: f64,
) {
    if tod != TimeOfDay::Night {
        return;
    }

    let flicker = (0.94 + 0.06 * (t * 3.6).sin()) as f32;
    // Seaside driftwood lantern warm golden halo centered on lantern bulb at (164, 30)
    for ly in 10..58 {
        let py = oy + ly;
        let dy = (ly as f32 - 30.0) * 0.90;
        for lx in 132..(MIN_W as i32) {
            let px = ox + lx;
            if fb.alpha_at(px, py) != 255 {
                continue;
            }
            let dx = (lx as f32 - 164.0) * 0.85;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist > 2.0 && dist < 28.0 {
                let falloff = (1.0 - dist / 28.0).powf(1.6) * 0.44 * flicker;
                fb.blend_opaque_pixel(px, py, AMBER_GOLD, falloff);
            }
        }
    }

    // Underwater bioluminescent glows tracking the hovering Squid + Pearl Clam + Anemones + Hero Coral
    let squid_x = 65.0 + ((t * 0.45).sin() * 3.0) as f32;
    let squid_y = 62.0 + ((t * 1.35).sin() * 2.2) as f32;
    let bio_pulse = (0.88 + 0.12 * (t * 2.1).sin()) as f32;

    let glows: [(f32, f32, f32, [u8; 3], f32); 5] = [
        (squid_x, squid_y, 13.0, [0x78, 0xEC, 0xE2], 0.30 * bio_pulse),
        (62.0, 82.0, 11.0, [0xFF, 0xEC, 0xA4], 0.26),
        (74.0, 82.0, 10.0, [0x88, 0xEE, 0xE4], 0.30 * bio_pulse),
        (111.0, 82.0, 10.0, [0x9C, 0xE2, 0xEC], 0.25),
        (24.0, 61.0, 11.0, [0xFF, 0x98, 0x7A], 0.22),
    ];

    for (gx, gy, rad, gcol, strength) in glows {
        let y0 = ((gy - rad).floor() as i32).max(44);
        let y1 = ((gy + rad).ceil() as i32).min(86);
        let x0 = ((gx - rad).floor() as i32).max(2);
        let x1 = ((gx + rad).ceil() as i32).min(177);
        for ly in y0..=y1 {
            let py = oy + ly;
            let dy = ly as f32 - gy;
            for lx in x0..=x1 {
                let px = ox + lx;
                if fb.alpha_at(px, py) != 255 {
                    continue;
                }
                let dx = lx as f32 - gx;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist < rad {
                    let a = (1.0 - dist / rad).powf(1.5) * strength;
                    fb.blend_opaque_pixel(px, py, gcol, a);
                }
            }
        }
    }
}

fn draw_ocean_canyon_and_fog(
    fb: &mut Framebuffer,
    ox: i32,
    oy: i32,
    tod: TimeOfDay,
    t: f64,
) {
    let (c_glow, c_mid, c_deep, c_abyss): ([u8; 3], [u8; 3], [u8; 3], [u8; 3]) = match tod {
        TimeOfDay::Morning => (
            [0x86, 0xEC, 0xE2],
            [0x3A, 0x94, 0xAE],
            [0x1A, 0x3C, 0x62],
            [0x13, 0x28, 0x4A],
        ),
        TimeOfDay::Day => (
            [0x7A, 0xE6, 0xDF],
            [0x34, 0x8C, 0xA8],
            [0x17, 0x37, 0x5C],
            [0x12, 0x26, 0x48],
        ),
        TimeOfDay::Evening => (
            [0xA8, 0xCE, 0xBA],
            [0x46, 0x7A, 0x94],
            [0x20, 0x38, 0x5B],
            [0x17, 0x28, 0x48],
        ),
        TimeOfDay::Night => (
            [0x3A, 0x7C, 0x92],
            [0x1E, 0x49, 0x6E],
            [0x13, 0x28, 0x49],
            [0x0E, 0x1D, 0x3A],
        ),
    };

    for ly in 43..87 {
        let depth_t = (ly as f32 - 43.0) / 43.0;
        for lx in 3..177 {
            if !cove_water_mask(lx, ly) {
                continue;
            }
            let fx = lx as f32;
            let fy = ly as f32;
            let sun_x = (fx - 76.0 + (fy - 43.0) * 0.22) / (30.0 + (fy - 43.0) * 0.35);
            let sun_cone = (-(sun_x * sun_x)).exp() * (-((fy - 43.0) / 24.0).powf(1.3)).exp();
            let cx = (fx - 82.0) / 26.0;
            let cy = (fy - 72.0) / 14.0;
            let chasm = (-(cx * cx + cy * cy)).exp();

            let d = (depth_t * 0.98 + 0.34 * chasm - 0.52 * sun_cone).clamp(0.0, 1.0);
            let col = if d < 0.35 {
                lerp_rgb(c_glow, c_mid, d / 0.35)
            } else if d < 0.72 {
                lerp_rgb(c_mid, c_deep, (d - 0.35) / 0.37)
            } else {
                lerp_rgb(c_deep, c_abyss, (d - 0.72) / 0.28)
            };
            put_raw(fb, ox, oy, lx, ly, col);
        }
    }

    // Subtle shimmering underwater sunbeams filtering into the upper turquoise canyon
    if tod != TimeOfDay::Night {
        let shaft_c = if tod == TimeOfDay::Evening {
            [0xF2, 0xD8, 0xA8]
        } else {
            [0xA8, 0xF4, 0xEC]
        };
        let sway = ((t * 0.55).sin() * 1.4) as f32;
        for ly in 43..64 {
            let yf = (1.0 - (ly as f32 - 43.0) / 21.0).max(0.0);
            for lx in 44..116 {
                if !cove_water_mask(lx, ly) {
                    continue;
                }
                let u = (lx as f32 - 77.0 + sway) + (ly as f32 - 43.0) * 0.38;
                let s1 = (-((u + 10.0) / 6.5).powi(2)).exp();
                let s2 = (-((u - 5.0) / 8.5).powi(2)).exp();
                let a = s1.max(s2) * yf.powf(1.3) * 0.22;
                if a > 0.02 {
                    fb.blend_opaque_pixel(ox + lx, oy + ly, shaft_c, a);
                }
            }
        }
    }
}

fn draw_far_foggy_canyon_walls(
    fb: &mut Framebuffer,
    ox: i32,
    oy: i32,
    tod: TimeOfDay,
    t: f64,
) {
    let (far_wall, fog_purple, fog_rose, fog_teal, manta_c, fog_haze) = match tod {
        TimeOfDay::Morning | TimeOfDay::Day => (
            [0x1B, 0x45, 0x6A],
            [0x54, 0x62, 0x98],
            [0x62, 0x52, 0x82],
            [0x32, 0x76, 0x8E],
            [0x18, 0x3C, 0x60],
            [0x1B, 0x45, 0x6A],
        ),
        TimeOfDay::Evening => (
            [0x24, 0x42, 0x64],
            [0x60, 0x5B, 0x84],
            [0x6C, 0x54, 0x76],
            [0x3A, 0x68, 0x82],
            [0x1D, 0x36, 0x56],
            [0x26, 0x42, 0x64],
        ),
        TimeOfDay::Night => (
            [0x14, 0x2F, 0x52],
            [0x39, 0x44, 0x72],
            [0x44, 0x38, 0x64],
            [0x22, 0x4C, 0x6E],
            [0x10, 0x26, 0x46],
            [0x13, 0x2B, 0x4E],
        ),
    };

    for ly in 46..84 {
        let tf = (ly as f32 - 46.0) / 38.0;
        let l_edge = (34.0 + 36.0 * tf.powf(0.78) + 3.0 * (ly as f32 * 0.28).sin()).round() as i32;
        for lx in 14..l_edge.min(74) {
            if cove_water_mask(lx, ly) {
                fb.blend_opaque_pixel(ox + lx, oy + ly, far_wall, 0.58);
            }
        }
        let r_edge = (136.0 - 38.0 * tf.powf(0.78) + 3.0 * (ly as f32 * 0.26).cos()).round() as i32;
        for lx in r_edge.max(92)..165 {
            if cove_water_mask(lx, ly) {
                fb.blend_opaque_pixel(ox + lx, oy + ly, far_wall, 0.58);
            }
        }
    }

    // Abundant misty distant coral domes & bushes receding into the deep foggy canyon
    let domes: [(i32, i32, i32, i32, [u8; 3]); 10] = [
        (36, 54, 7, 5, fog_purple),
        (46, 60, 7, 5, fog_rose),
        (54, 66, 6, 4, fog_teal),
        (61, 72, 6, 4, fog_purple),
        (67, 76, 5, 3, fog_rose),
        (120, 56, 7, 5, fog_purple),
        (110, 62, 7, 5, fog_rose),
        (103, 68, 6, 4, fog_teal),
        (96, 73, 6, 4, fog_purple),
        (91, 77, 5, 3, fog_teal),
    ];
    for (cx, cy, rx, ry, col) in domes {
        for dy in -ry..=ry {
            for dx in -rx..=rx {
                let d2 = (dx as f32 / rx as f32).powi(2) + (dy as f32 / ry as f32).powi(2);
                if d2 <= 1.0 && cove_water_mask(cx + dx, cy + dy) {
                    fb.blend_opaque_pixel(ox + cx + dx, oy + cy + dy, col, 0.46);
                }
            }
        }
    }

    // Abundant distant misty branching sea-fans along BOTH canyon walls
    let far_fans: [(i32, i32, i32, [u8; 3]); 8] = [
        (39, 54, 9, fog_rose),
        (48, 60, 10, fog_purple),
        (56, 67, 9, fog_teal),
        (64, 74, 7, fog_rose),
        (116, 56, 10, fog_teal),
        (108, 62, 10, fog_purple),
        (100, 69, 9, fog_rose),
        (94, 74, 7, fog_teal),
    ];
    for (fx, fy, h, col) in far_fans {
        for dy in 0..h {
            let yy = fy - dy;
            if cove_water_mask(fx, yy) {
                fb.blend_opaque_pixel(ox + fx, oy + yy, col, 0.44);
            }
            if dy > 2 && dy % 2 == 0 {
                let sp = (dy / 2 + 1).min(4);
                for s in [-sp, sp] {
                    if cove_water_mask(fx + s, yy) {
                        fb.blend_opaque_pixel(ox + fx + s, oy + yy, col, 0.34);
                    }
                }
            }
        }
    }

    // Graceful far silhouette of a Manta Ray gliding lazily across the deep blue ocean fog!
    let mx = 82 + ((t * 0.16).sin() * 11.0).round() as i32;
    let my = 54 + ((t * 0.48).cos() * 1.5).round() as i32;
    let wing_flap = if ((t * 1.8) as usize) % 2 == 0 { 0 } else { 1 };
    let manta: [(i32, i32); 23] = [
        (-5, wing_flap),
        (-4, 0),
        (-3, -1),
        (-2, -1),
        (-1, -1),
        (0, -1),
        (1, -1),
        (2, -1),
        (3, 0),
        (4, wing_flap),
        (-3, 0),
        (-2, 0),
        (-1, 0),
        (0, 0),
        (1, 0),
        (2, 0),
        (-1, 1),
        (0, 1),
        (1, 1),
        (2, 1),
        (4, 1),
        (5, 1),
        (6, 2),
    ];
    for (dx, dy) in manta {
        let px = mx + dx;
        let py = my + dy;
        if cove_water_mask(px, py) {
            fb.blend_opaque_pixel(ox + px, oy + py, manta_c, 0.48);
        }
    }

    // Soft misty underwater fog veil sweeping across the deep chasm floor (y=62..80)
    for ly in 62..81 {
        let fy = 1.0 - (ly as f32 - 71.0).abs() / 10.5;
        for lx in 44..120 {
            if cove_water_mask(lx, ly) {
                let fx = 1.0 - (lx as f32 - 82.0).abs() / 40.0;
                let a = (fy * fx).max(0.0) * 0.28;
                if a > 0.02 {
                    fb.blend_opaque_pixel(ox + lx, oy + ly, fog_haze, a);
                }
            }
        }
    }
}

fn draw_sunlit_golden_sand_path(fb: &mut Framebuffer, ox: i32, oy: i32, tod: TimeOfDay) {
    let (s_bright, s_warm, s_deep) = match tod {
        TimeOfDay::Morning | TimeOfDay::Day => {
            ([0xFF, 0xE6, 0x94], [0xEA, 0xB8, 0x6A], [0x8A, 0x8E, 0x7A])
        }
        TimeOfDay::Evening => ([0xF6, 0xCC, 0x86], [0xD8, 0x9C, 0x64], [0x76, 0x74, 0x70]),
        TimeOfDay::Night => ([0x7C, 0xA8, 0xB2], [0x4A, 0x76, 0x8C], [0x24, 0x45, 0x62]),
    };

    for ly in 76..87 {
        let t = (ly as f32 - 76.0) / 10.0;
        let center_x = 81.0 - 1.5 * (t * std::f32::consts::PI).sin();
        let half_w = 12.0 + 26.0 * t.powf(0.85);
        let x0 = (center_x - half_w - 4.0) as i32;
        let x1 = (center_x + half_w + 5.0) as i32;
        for lx in x0..x1 {
            if !cove_water_mask(lx, ly) {
                continue;
            }
            let dx_norm = (lx as f32 - center_x).abs() / half_w;
            if dx_norm <= 1.15 {
                let sun = (1.0 - dx_norm * 0.85).max(0.0) * (0.35 + 0.65 * t);
                let mut col = if sun > 0.55 {
                    lerp_rgb(s_warm, s_bright, (sun - 0.55) / 0.45)
                } else {
                    lerp_rgb(s_deep, s_warm, sun / 0.55)
                };
                if (ly == 81 || ly == 84) && dx_norm < 0.65 {
                    col = lerp_rgb(col, s_bright, 0.35);
                }
                let edge_a = if dx_norm < 0.85 {
                    1.0
                } else {
                    (1.0 - (dx_norm - 0.85) / 0.30).max(0.0)
                };
                let back_a = (0.40 + t * 0.75).min(1.0);
                fb.blend_opaque_pixel(ox + lx, oy + ly, col, edge_a * back_a);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_organic_reef_boulder(
    fb: &mut Framebuffer,
    ox: i32,
    oy: i32,
    cx: i32,
    cy: i32,
    rx: i32,
    ry: i32,
    top_c: [u8; 3],
    mid_c: [u8; 3],
    bot_c: [u8; 3],
    tod: TimeOfDay,
    outline_top: bool,
    allow_outside: bool,
) {
    let tc = tint_rgb(top_c, tod);
    let mc = tint_rgb(mid_c, tod);
    let bc = tint_rgb(bot_c, tod);
    let ink = tint_rgb(INK_PLUM, tod);
    let frx = rx as f32;
    let fry = ry as f32;
    for dy in -(ry + 1)..=(ry + 1) {
        for dx in -(rx + 1)..=(rx + 1) {
            let lx = cx + dx;
            let ly = cy + dy;
            if !(1..(MIN_W as i32 - 1)).contains(&lx) || !(32..87).contains(&ly) {
                continue;
            }
            let wob = 0.08 * (lx as f32 * 0.6 + ly as f32 * 0.4).sin();
            let d2 = (dx as f32 / frx).powi(2) + (dy as f32 / fry).powi(2) + wob;
            if d2 <= 1.0 {
                let grain = ((lx.wrapping_mul(17) + ly.wrapping_mul(31))
                    ^ (lx.wrapping_mul(7) - ly.wrapping_mul(13)))
                    & 7;
                let c = if (dy as f32) < -fry * 0.28 {
                    if grain != 0 { tc } else { mc }
                } else if (dy as f32) < fry * 0.22 {
                    if grain == 0 && dx < 0 {
                        tc
                    } else if grain == 7 {
                        bc
                    } else {
                        mc
                    }
                } else if grain == 0 {
                    mc
                } else {
                    bc
                };
                if allow_outside || cove_water_mask(lx, ly) {
                    put_raw(fb, ox, oy, lx, ly, c);
                }
            } else if outline_top && d2 <= 1.24 && dy < 0 {
                put_raw(fb, ox, oy, lx, ly, ink);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_lush_coral_fan(
    fb: &mut Framebuffer,
    ox: i32,
    oy: i32,
    cx: i32,
    by: i32,
    scale: f32,
    main_c: [u8; 3],
    hi_c: [u8; 3],
    sh_c: [u8; 3],
    tod: TimeOfDay,
    fog_blend: f32,
) {
    let mc = tint_rgb(main_c, tod);
    let hc = tint_rgb(hi_c, tod);
    let sc = tint_rgb(sh_c, tod);
    let branches: [(i32, i32); 11] = [
        (-7, -7),
        (-5, -11),
        (-3, -14),
        (0, -15),
        (3, -13),
        (6, -10),
        (8, -6),
        (-4, -7),
        (-1, -10),
        (2, -9),
        (5, -6),
    ];
    for (bx, btop) in branches {
        let tx = (bx as f32 * scale).round() as i32;
        let ty = (btop as f32 * scale).round() as i32;
        let steps = tx.abs().max(ty.abs()).max(1);
        for i in 0..=steps {
            let frac = i as f32 / steps as f32;
            let curve = (frac * 3.14).sin() * if bx < 0 { 0.8 } else { -0.8 };
            let lx = cx + (tx as f32 * frac + curve).round() as i32;
            let ly = by + (ty as f32 * frac).round() as i32;
            if !(1..(MIN_W as i32 - 1)).contains(&lx) || !(40..87).contains(&ly) {
                continue;
            }
            let col = if frac > 0.72 {
                hc
            } else if frac > 0.30 {
                mc
            } else {
                sc
            };
            if fog_blend > 0.0 {
                fb.blend_opaque_pixel(ox + lx, oy + ly, col, 1.0 - fog_blend);
            } else {
                put_raw(fb, ox, oy, lx, ly, col);
            }
            if frac < 0.75 && (1..(MIN_W as i32 - 1)).contains(&(lx + 1)) {
                let col2 = if frac > 0.45 { mc } else { sc };
                if fog_blend > 0.0 {
                    fb.blend_opaque_pixel(ox + lx + 1, oy + ly, col2, 1.0 - fog_blend);
                } else {
                    put_raw(fb, ox, oy, lx + 1, ly, col2);
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_table_coral(
    fb: &mut Framebuffer,
    ox: i32,
    oy: i32,
    cx: i32,
    by: i32,
    hi_c: [u8; 3],
    mid_c: [u8; 3],
    sh_c: [u8; 3],
    tod: TimeOfDay,
    fog_blend: f32,
) {
    let hc = tint_rgb(hi_c, tod);
    let mc = tint_rgb(mid_c, tod);
    let sc = tint_rgb(sh_c, tod);
    for dy in 0..6 {
        for dx in -1..=1 {
            let lx = cx + dx;
            let ly = by - dy;
            if (1..(MIN_W as i32 - 1)).contains(&lx) && (42..87).contains(&ly) {
                let c = if dx == 1 { sc } else { mc };
                if fog_blend > 0.0 {
                    fb.blend_opaque_pixel(ox + lx, oy + ly, c, 1.0 - fog_blend);
                } else {
                    put_raw(fb, ox, oy, lx, ly, c);
                }
            }
        }
    }
    for (py_off, hw) in [(-5, 7i32), (-2, 5i32)] {
        for dx in -hw..=hw {
            let lx = cx + dx;
            let ly = by + py_off;
            if (1..(MIN_W as i32 - 1)).contains(&lx) && (42..87).contains(&ly) {
                let c1 = if dx.abs() < hw { hc } else { mc };
                let c2 = if dx < 0 { mc } else { sc };
                if fog_blend > 0.0 {
                    fb.blend_opaque_pixel(ox + lx, oy + ly, c1, 1.0 - fog_blend);
                    if dx.abs() < hw {
                        fb.blend_opaque_pixel(ox + lx, oy + ly + 1, c2, 1.0 - fog_blend);
                    }
                } else {
                    put_raw(fb, ox, oy, lx, ly, c1);
                    if dx.abs() < hw {
                        put_raw(fb, ox, oy, lx, ly + 1, c2);
                    }
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_polyp_dome(
    fb: &mut Framebuffer,
    ox: i32,
    oy: i32,
    cx: i32,
    cy: i32,
    rx: i32,
    ry: i32,
    hi_c: [u8; 3],
    mid_c: [u8; 3],
    sh_c: [u8; 3],
    tod: TimeOfDay,
    fog_blend: f32,
) {
    let hc = tint_rgb(hi_c, tod);
    let mc = tint_rgb(mid_c, tod);
    let sc = tint_rgb(sh_c, tod);
    let frx = rx as f32;
    let fry = ry as f32;
    for dy in -ry..=ry {
        for dx in -rx..=rx {
            let lx = cx + dx;
            let ly = cy + dy;
            if !(1..(MIN_W as i32 - 1)).contains(&lx) || !(40..87).contains(&ly) {
                continue;
            }
            let d2 = (dx as f32 / frx).powi(2) + (dy as f32 / fry).powi(2);
            if d2 <= 1.0 {
                let dot = (lx * 3 + ly * 5).rem_euclid(4) == 0;
                let c = if (dy as f32) < -fry * 0.2 {
                    if dot { hc } else { mc }
                } else if (dy as f32) < fry * 0.3 {
                    if dot && dx < 0 { hc } else { mc }
                } else {
                    sc
                };
                if fog_blend > 0.0 {
                    fb.blend_opaque_pixel(ox + lx, oy + ly, c, 1.0 - fog_blend);
                } else {
                    put_raw(fb, ox, oy, lx, ly, c);
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_lush_branching_kelp(
    fb: &mut Framebuffer,
    ox: i32,
    oy: i32,
    cx: i32,
    by: i32,
    height: i32,
    sway_dir: f32,
    tod: TimeOfDay,
    fog_blend: f32,
    t: f64,
) {
    let hi = tint_rgb(KELP_BRIGHT, tod);
    let mid = tint_rgb(KELP_MID, tod);
    let lo = tint_rgb(KELP_DARK, tod);
    let wave_t = (t * 1.45) as f32;
    for i in 0..height {
        let ly = by - i;
        if !(43..87).contains(&ly) {
            continue;
        }
        let tip_amp = (i as f32 / height.max(1) as f32).powf(0.85);
        let sway = ((i as f32 * 0.32 + wave_t * 0.7).sin() * (1.2 + 0.8 * tip_amp) * sway_dir)
            .round() as i32;
        let lx = cx + sway;
        if !(1..(MIN_W as i32 - 1)).contains(&lx) {
            continue;
        }
        let c = if (i as f32) > height as f32 * 0.65 {
            hi
        } else if (i as f32) > height as f32 * 0.25 {
            mid
        } else {
            lo
        };
        if fog_blend > 0.0 {
            fb.blend_opaque_pixel(ox + lx, oy + ly, c, 1.0 - fog_blend);
        } else {
            put_raw(fb, ox, oy, lx, ly, c);
        }
        if i >= 2 && i % 3 == 0 {
            let side = if (i / 3) % 2 == 0 { 1 } else { -1 };
            for s in [1, 2] {
                let llx = lx + side * s;
                let lly = ly - if s == 2 { 1 } else { 0 };
                if (1..(MIN_W as i32 - 1)).contains(&llx) && (43..87).contains(&lly) {
                    let lc = if s == 2 { hi } else { mid };
                    if fog_blend > 0.0 {
                        let mult = if s == 1 { 0.95 } else { 0.85 };
                        fb.blend_opaque_pixel(ox + llx, oy + lly, lc, (1.0 - fog_blend) * mult);
                    } else {
                        put_raw(fb, ox, oy, llx, lly, lc);
                    }
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_tube_sponge(
    fb: &mut Framebuffer,
    ox: i32,
    oy: i32,
    cx: i32,
    by: i32,
    heights: &[i32],
    tod: TimeOfDay,
    fog_blend: f32,
    is_gold: bool,
) {
    let (hc, mc, sc) = if is_gold {
        (
            tint_rgb(HONEY_GLOW, tod),
            tint_rgb(AMBER_GOLD, tod),
            tint_rgb(OAK_WARM, tod),
        )
    } else {
        (
            tint_rgb(REEF_ROSE_HI, tod),
            tint_rgb(REEF_ROSE, tod),
            tint_rgb(REEF_PLUM, tod),
        )
    };
    let half = (heights.len() / 2) as i32;
    for (idx, &h) in heights.iter().enumerate() {
        let tx = cx + (idx as i32 - half) * 3;
        for dy in 0..h {
            let py = by - dy;
            if !(1..(MIN_W as i32 - 2)).contains(&tx) || !(43..87).contains(&py) {
                continue;
            }
            if dy == h - 1 {
                for ox2 in [0, 1] {
                    if fog_blend > 0.0 {
                        fb.blend_opaque_pixel(ox + tx + ox2, oy + py, hc, 1.0 - fog_blend);
                    } else {
                        put_raw(fb, ox, oy, tx + ox2, py, hc);
                    }
                }
            } else if fog_blend > 0.0 {
                fb.blend_opaque_pixel(ox + tx, oy + py, mc, 1.0 - fog_blend);
                fb.blend_opaque_pixel(ox + tx + 1, oy + py, sc, 1.0 - fog_blend);
            } else {
                put_raw(fb, ox, oy, tx, py, mc);
                put_raw(fb, ox, oy, tx + 1, py, sc);
            }
        }
    }
}

fn draw_sea_anemone(
    fb: &mut Framebuffer,
    ox: i32,
    oy: i32,
    cx: i32,
    by: i32,
    tod: TimeOfDay,
    is_rose: bool,
    t: f64,
) {
    let base_c = tint_rgb(if is_rose { REEF_ROSE } else { REEF_PLUM }, tod);
    let tent_c = tint_rgb(if is_rose { REEF_ORANGE_HI } else { REEF_LAVENDER }, tod);
    let tip_c = if tod == TimeOfDay::Night {
        HONEY_GLOW
    } else {
        tint_rgb(if is_rose { HONEY_GLOW } else { REEF_CYAN_HI }, tod)
    };
    let sway = if ((t * 2.2) as usize) % 2 == 0 { 0 } else { 1 };
    for dx in -4..=4 {
        put_raw(fb, ox, oy, cx + dx, by, base_c);
        if dx.abs() <= 3 {
            put_raw(fb, ox, oy, cx + dx, by - 1, base_c);
        }
    }
    for (tx, th) in [(-4, 4), (-2, 5), (0, 6), (2, 5), (4, 4)] {
        for dy in 1..=th {
            let lean = if dy > 3 {
                if tx > 0 {
                    1
                } else if tx < 0 {
                    -1
                } else {
                    sway
                }
            } else {
                0
            };
            let px = cx + tx + lean;
            let py = by - dy;
            put_raw(fb, ox, oy, px, py, if dy == th { tip_c } else { tent_c });
        }
    }
}

fn draw_giant_clam(
    fb: &mut Framebuffer,
    ox: i32,
    oy: i32,
    cx: i32,
    cy: i32,
    tod: TimeOfDay,
    t: f64,
) {
    let sh_c = tint_rgb(REEF_VIOLET, tod);
    let hi_c = tint_rgb(PARCHMENT_MID, tod);
    let in_c = tint_rgb(REEF_ROSE, tod);
    let pearl = if tod == TimeOfDay::Night || ((t * 1.8) as usize) % 3 == 0 {
        HONEY_GLOW
    } else {
        CREAM_PAPER
    };
    for dx in -5..=5 {
        put_raw(fb, ox, oy, cx + dx, cy, sh_c);
        if dx.abs() <= 4 {
            put_raw(
                fb,
                ox,
                oy,
                cx + dx,
                cy - 1,
                if dx % 2 == 0 { hi_c } else { sh_c },
            );
        }
        if dx.abs() <= 3 {
            put_raw(fb, ox, oy, cx + dx, cy - 2, in_c);
        }
        if dx.abs() <= 4 {
            put_raw(
                fb,
                ox,
                oy,
                cx + dx,
                cy - 3,
                if dx % 2 == 0 { hi_c } else { sh_c },
            );
        }
    }
    for (dx, dy) in [(0, -2), (1, -2), (0, -3)] {
        put_raw(fb, ox, oy, cx + dx, cy + dy, pearl);
    }
}

fn draw_left_lush_coral_wall(
    fb: &mut Framebuffer,
    ox: i32,
    oy: i32,
    tod: TimeOfDay,
    t: f64,
) {
    // 1. Stepped organic underwater reef rock foundation
    let boulders: [(i32, i32, i32, i32, [u8; 3], [u8; 3], [u8; 3]); 6] = [
        (12, 48, 9, 5, OAK_WARM, REEF_VIOLET, DEEP_SLATE),
        (10, 58, 11, 7, REEF_PLUM, REEF_VIOLET, INK_PLUM),
        (17, 67, 14, 8, CEDAR_BASE, REEF_PLUM, DEEP_SLATE),
        (12, 77, 13, 9, REEF_VIOLET, DEEP_SLATE, INK_PLUM),
        (29, 79, 15, 7, REEF_PLUM, REEF_VIOLET, DEEP_SLATE),
        (45, 83, 14, 5, CEDAR_BASE, REEF_VIOLET, DEEP_SLATE),
    ];
    for (cx, cy, rx, ry, tc, mc, bc) in boulders {
        draw_organic_reef_boulder(fb, ox, oy, cx, cy, rx, ry, tc, mc, bc, tod, false, true);
    }

    // 2. Above-water sunlit tidepool rock (Si Kodock's perch!)
    draw_organic_reef_boulder(
        fb,
        ox,
        oy,
        14,
        43,
        9,
        4,
        PARCHMENT_MID,
        SAND_HI,
        OAK_WARM,
        tod,
        true,
        true,
    );
    draw_organic_reef_boulder(
        fb,
        ox,
        oy,
        9,
        45,
        5,
        3,
        SAND_HI,
        OAK_WARM,
        CEDAR_BASE,
        tod,
        true,
        true,
    );
    for (gx, gy) in [(6, 40), (8, 39), (19, 40)] {
        put_tinted(fb, ox, oy, gx, gy, SAGE_LEAF, tod);
        put_tinted(fb, ox, oy, gx, gy - 1, SPROUT_TIP, tod);
    }

    // 3. PACKED MULTI-LAYER CORALS CLIMBING EVERY INCH OF THE LEFT WALL!
    draw_lush_coral_fan(fb, ox, oy, 19, 53, 0.72, REEF_CYAN, REEF_CYAN_HI, DENIM_COZY, tod, 0.14);
    draw_polyp_dome(fb, ox, oy, 10, 54, 6, 4, REEF_LAVENDER, REEF_PLUM, REEF_VIOLET, tod, 0.12);
    draw_polyp_dome(fb, ox, oy, 25, 58, 7, 5, REEF_LAVENDER, REEF_PLUM, REEF_VIOLET, tod, 0.18);
    draw_lush_branching_kelp(fb, ox, oy, 6, 66, 13, 1.0, tod, 0.08, t);
    draw_lush_branching_kelp(fb, ox, oy, 31, 70, 14, -1.0, tod, 0.16, t);

    draw_table_coral(fb, ox, oy, 36, 65, REEF_ROSE_HI, REEF_ROSE, REEF_PLUM, tod, 0.18);
    draw_polyp_dome(fb, ox, oy, 14, 66, 6, 4, REEF_ROSE_HI, REEF_ROSE, REEF_PLUM, tod, 0.10);
    draw_polyp_dome(fb, ox, oy, 42, 72, 7, 4, REEF_CYAN_HI, REEF_LAVENDER, REEF_VIOLET, tod, 0.18);
    draw_lush_coral_fan(fb, ox, oy, 24, 67, 1.12, REEF_ORANGE, HONEY_GLOW, REEF_ROSE, tod, 0.04);
    draw_lush_coral_fan(fb, ox, oy, 38, 75, 0.88, REEF_ROSE, REEF_ROSE_HI, REEF_PLUM, tod, 0.10);
    draw_table_coral(fb, ox, oy, 48, 77, REEF_ORANGE_HI, REEF_ORANGE, TERRACOTTA, tod, 0.12);

    draw_lush_branching_kelp(fb, ox, oy, 5, 81, 15, 1.0, tod, 0.02, t);
    draw_polyp_dome(fb, ox, oy, 19, 75, 6, 4, KELP_BRIGHT, KELP_MID, KELP_DARK, tod, 0.06);
    draw_lush_coral_fan(fb, ox, oy, 11, 81, 1.00, REEF_ROSE, REEF_ROSE_HI, REEF_PLUM, tod, 0.0);
    draw_tube_sponge(fb, ox, oy, 19, 82, &[6, 9, 7], tod, 0.0, true);
    draw_lush_coral_fan(fb, ox, oy, 28, 84, 0.98, REEF_ORANGE, HONEY_GLOW, TERRACOTTA, tod, 0.0);
    draw_polyp_dome(fb, ox, oy, 36, 84, 6, 4, REEF_LAVENDER, REEF_PLUM, REEF_VIOLET, tod, 0.0);
    draw_tube_sponge(fb, ox, oy, 44, 83, &[6, 10, 7], tod, 0.04, true);
    draw_polyp_dome(fb, ox, oy, 52, 84, 6, 3, KELP_BRIGHT, KELP_MID, KELP_DARK, tod, 0.04);
    draw_lush_coral_fan(fb, ox, oy, 56, 85, 0.68, REEF_CYAN, REEF_CYAN_HI, DENIM_COZY, tod, 0.04);
    draw_sea_anemone(fb, ox, oy, 62, 85, tod, true, t);
}

fn draw_right_seaside_cliff_and_lush_reef(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    ox: i32,
    oy: i32,
    tod: TimeOfDay,
    wind: f64,
    t: f64,
) {
    // 1. Sturdy solid stepped underwater reef cliff foundation
    let cliff_boulders: [(i32, i32, i32, i32, [u8; 3], [u8; 3], [u8; 3]); 7] = [
        (134, 48, 16, 6, SAND_HI, OAK_WARM, CEDAR_BASE),
        (154, 49, 17, 7, OAK_WARM, CEDAR_BASE, BARK_DARK),
        (144, 57, 20, 8, CEDAR_BASE, REEF_PLUM, DEEP_SLATE),
        (158, 62, 16, 9, OAK_WARM, REEF_VIOLET, DEEP_SLATE),
        (152, 72, 21, 9, REEF_PLUM, REEF_VIOLET, INK_PLUM),
        (136, 80, 19, 7, REEF_VIOLET, DEEP_SLATE, INK_PLUM),
        (161, 81, 15, 7, REEF_PLUM, DEEP_SLATE, INK_PLUM),
    ];
    for (cx, cy, rx, ry, tc, mc, bc) in cliff_boulders {
        draw_organic_reef_boulder(fb, ox, oy, cx, cy, rx, ry, tc, mc, bc, tod, false, true);
    }

    // 2. PACKED MULTI-LAYER CORALS CLIMBING EVERY INCH OF THE RIGHT CLIFF WALL!
    draw_lush_coral_fan(fb, ox, oy, 130, 53, 0.80, REEF_CYAN, REEF_CYAN_HI, DENIM_COZY, tod, 0.14);
    draw_polyp_dome(fb, ox, oy, 141, 54, 6, 4, REEF_ROSE_HI, REEF_ROSE, REEF_PLUM, tod, 0.12);
    draw_lush_coral_fan(fb, ox, oy, 152, 55, 0.78, REEF_ORANGE, HONEY_GLOW, TERRACOTTA, tod, 0.10);
    draw_polyp_dome(fb, ox, oy, 164, 56, 7, 5, REEF_LAVENDER, REEF_PLUM, REEF_VIOLET, tod, 0.10);

    draw_table_coral(fb, ox, oy, 127, 62, REEF_ROSE_HI, REEF_ROSE, REEF_PLUM, tod, 0.16);
    draw_lush_coral_fan(fb, ox, oy, 139, 66, 0.95, REEF_ORANGE, HONEY_GLOW, REEF_ROSE, tod, 0.10);
    draw_tube_sponge(fb, ox, oy, 150, 64, &[6, 9, 7], tod, 0.10, true);
    draw_polyp_dome(fb, ox, oy, 159, 68, 8, 5, REEF_LAVENDER, REEF_PLUM, REEF_VIOLET, tod, 0.08);
    draw_lush_coral_fan(fb, ox, oy, 168, 69, 0.85, REEF_ROSE, REEF_ROSE_HI, REEF_PLUM, tod, 0.06);
    draw_polyp_dome(fb, ox, oy, 146, 73, 7, 4, REEF_CYAN_HI, REEF_CYAN, DENIM_COZY, tod, 0.08);
    draw_table_coral(fb, ox, oy, 131, 73, REEF_ORANGE_HI, REEF_ORANGE, TERRACOTTA, tod, 0.10);

    // Dense swaying emerald-lime branching kelp thicket climbing the right canyon slope!
    draw_lush_branching_kelp(fb, ox, oy, 111, 82, 16, 1.0, tod, 0.14, t);
    draw_lush_branching_kelp(fb, ox, oy, 116, 83, 21, -1.0, tod, 0.10, t);
    draw_lush_branching_kelp(fb, ox, oy, 121, 84, 24, 1.0, tod, 0.06, t);
    draw_lush_branching_kelp(fb, ox, oy, 126, 82, 20, -1.0, tod, 0.08, t);
    draw_lush_branching_kelp(fb, ox, oy, 132, 83, 17, 1.0, tod, 0.08, t);
    draw_lush_branching_kelp(fb, ox, oy, 162, 79, 14, -1.0, tod, 0.06, t);
    draw_lush_branching_kelp(fb, ox, oy, 170, 79, 16, 1.0, tod, 0.04, t);

    // Lower-right foreground super-abundant jewel coral bed
    draw_sea_anemone(fb, ox, oy, 111, 85, tod, false, t);
    draw_polyp_dome(fb, ox, oy, 120, 84, 6, 4, REEF_CYAN_HI, REEF_LAVENDER, REEF_VIOLET, tod, 0.04);
    draw_tube_sponge(fb, ox, oy, 128, 84, &[6, 9, 6], tod, 0.02, false);
    draw_lush_coral_fan(fb, ox, oy, 137, 84, 1.02, REEF_ROSE, REEF_ROSE_HI, REEF_PLUM, tod, 0.0);
    draw_polyp_dome(fb, ox, oy, 145, 84, 6, 3, KELP_BRIGHT, KELP_MID, KELP_DARK, tod, 0.0);
    draw_lush_coral_fan(fb, ox, oy, 154, 84, 1.10, REEF_ORANGE, HONEY_GLOW, REEF_ROSE, tod, 0.0);
    draw_tube_sponge(fb, ox, oy, 166, 84, &[8, 12, 7], tod, 0.0, true);
    draw_polyp_dome(fb, ox, oy, 172, 83, 5, 4, REEF_ROSE_HI, REEF_ROSE, REEF_PLUM, tod, 0.0);

    // 3. Above-water sunlit coral-sand & limestone promontory (solidly fused to reef cliff below!)
    for (cx, cy, rx, ry) in [(126, 44, 13, 5), (145, 42, 18, 6), (161, 44, 13, 6)] {
        let frx = rx as f32;
        let fry = ry as f32;
        for dy in -(ry + 1)..=(ry + 1) {
            for dx in -(rx + 1)..=(rx + 1) {
                let lx = cx + dx;
                let ly = cy + dy;
                if !(112..176).contains(&lx) || !(35..50).contains(&ly) {
                    continue;
                }
                let d2 = (dx as f32 / frx).powi(2) + (dy as f32 / fry).powi(2);
                if d2 <= 1.0 {
                    let c = if (dy as f32) < -fry * 0.25 {
                        if (lx + ly) % 4 == 0 {
                            CREAM_PAPER
                        } else {
                            PARCHMENT_MID
                        }
                    } else if (dy as f32) < fry * 0.25 {
                        SAND_HI
                    } else if (dx as f32) < -frx * 0.15 {
                        OAK_WARM
                    } else {
                        CEDAR_BASE
                    };
                    put_tinted(fb, ox, oy, lx, ly, c, tod);
                } else if d2 <= 1.24 && dy < 0 {
                    put_tinted(fb, ox, oy, lx, ly, INK_PLUM, tod);
                }
            }
        }
    }

    // Coastal hibiscus shrubs perched atop the sandy right cliff shoulder
    for (bx, by, rx, ry) in [(152, 36, 7, 4), (165, 39, 6, 4)] {
        let frx = rx as f32;
        let fry = ry as f32;
        for dy in -(ry + 1)..=ry {
            for dx in -(rx + 1)..=(rx + 1) {
                let d2 = (dx as f32 / frx).powi(2) + (dy as f32 / fry).powi(2);
                let lx = bx + dx;
                let ly = by + dy;
                if d2 <= 1.0 {
                    let c = if dy < -2 {
                        SPROUT_TIP
                    } else if dy < 0 {
                        SAGE_LEAF
                    } else {
                        PINE_BASE
                    };
                    put_tinted(fb, ox, oy, lx, ly, c, tod);
                } else if d2 <= 1.3 && dy <= 0 {
                    put_tinted(fb, ox, oy, lx, ly, INK_PLUM, tod);
                }
            }
        }
    }
    for (fx, fy, fc) in [
        (150, 34, REEF_ROSE_HI),
        (156, 36, CORAL_FISH),
        (164, 37, HONEY_GLOW),
        (134, 40, CREAM_PAPER),
    ] {
        put_tinted(fb, ox, oy, fx, fy, fc, tod);
    }

    // 4. Reusable Modular Swaying Coconut Palm Tree Sprite (`scenery_palm_tree`, 48x44)
    // Positioned at (ox + 125, oy - 2) so trunk base sits flush on the sandy ridge at x=159, y=39
    // and lush fronds arch gracefully over the seated angler!
    let palm_sheet = assets.get("scenery_palm_tree");
    let palm_f = ((t * 1.15 * wind) as usize) % palm_sheet.frames.max(1);
    fb.blit_sprite(palm_sheet, palm_f, ox + 125, oy - 2, Some(tod));
}

fn draw_plump_coral_fish(
    fb: &mut Framebuffer,
    ox: i32,
    oy: i32,
    cx: i32,
    cy: i32,
    flip: bool,
    variant: u8,
    tod: TimeOfDay,
) {
    let (c_hi, c_mid, c_lo, stripe) = match variant {
        0 => (
            tint_rgb(HONEY_GLOW, tod),
            tint_rgb(REEF_ORANGE_HI, tod),
            tint_rgb(REEF_ORANGE, tod),
            tint_rgb(CREAM_PAPER, tod),
        ),
        1 => (
            tint_rgb(HONEY_GLOW, tod),
            tint_rgb(AMBER_GOLD, tod),
            tint_rgb(CORAL_FISH, tod),
            tint_rgb(HONEY_GLOW, tod),
        ),
        _ => (
            tint_rgb(WATER_FOAM, tod),
            tint_rgb(RIVER_SHALLOW, tod),
            tint_rgb(DENIM_COZY, tod),
            tint_rgb(AMBER_GOLD, tod),
        ),
    };
    let d = if flip { -1 } else { 1 };
    let pts: [(i32, i32, [u8; 3]); 29] = [
        (-1, -2, c_hi),
        (0, -2, c_hi),
        (1, -2, c_mid),
        (-3, -1, c_mid),
        (-2, -1, c_hi),
        (-1, -1, c_mid),
        (0, -1, stripe),
        (1, -1, c_mid),
        (2, -1, c_lo),
        (-4, 0, c_lo),
        (-3, 0, c_mid),
        (-2, 0, INK_PLUM),
        (-1, 0, c_mid),
        (0, 0, stripe),
        (1, 0, c_mid),
        (2, 0, c_lo),
        (3, 0, c_lo),
        (4, -1, c_mid),
        (4, 0, c_lo),
        (4, 1, c_mid),
        (-3, 1, c_lo),
        (-2, 1, c_mid),
        (-1, 1, c_lo),
        (0, 1, stripe),
        (1, 1, c_lo),
        (2, 1, c_lo),
        (-1, 2, c_lo),
        (0, 2, c_lo),
        (1, 2, c_lo),
    ];
    for (dx, dy, col) in pts {
        let lx = cx + dx * d;
        let ly = cy + dy;
        if cove_water_mask(lx, ly) {
            fb.blend_opaque_pixel(ox + lx, oy + ly, col, 0.94);
        }
    }
}

fn draw_reef_squid(
    fb: &mut Framebuffer,
    ox: i32,
    oy: i32,
    cx: i32,
    cy: i32,
    tod: TimeOfDay,
    pulse: usize,
) {
    let a_body = if tod == TimeOfDay::Night { 0.96 } else { 0.90 };
    let (mantle, hi, spot) = if tod == TimeOfDay::Night {
        ([0xD2, 0xF2, 0xF4], HONEY_GLOW, [0x76, 0xE6, 0xDC])
    } else {
        (
            tint_rgb(PEACH_SKIN, tod),
            tint_rgb(CREAM_PAPER, tod),
            tint_rgb(REEF_ROSE_HI, tod),
        )
    };
    let tail_shift = if pulse == 1 { 1 } else { 0 };
    let pixels: [(i32, i32, [u8; 3]); 29] = [
        (-4, -4, spot),
        (-3, -4, hi),
        (-2, -4, spot),
        (-5, -3, spot),
        (-4, -3, hi),
        (-3, -3, hi),
        (-2, -3, mantle),
        (-1, -3, spot),
        (-3, -2, hi),
        (-2, -2, mantle),
        (-1, -2, mantle),
        (0, -2, spot),
        (-2, -1, mantle),
        (-1, -1, hi),
        (0, -1, mantle),
        (1, -1, mantle),
        (-1, 0, mantle),
        (0, 0, INK_PLUM),
        (1, 0, mantle),
        (2, 0, INK_PLUM),
        (0, 1, mantle),
        (1, 1, mantle),
        (2, 1, spot),
        (1, 2, spot),
        (3, 2, mantle),
        (2 + tail_shift, 3, mantle),
        (4, 3, spot),
        (2 + tail_shift, 4, spot),
        (5 - tail_shift, 4, mantle),
    ];
    for (dx, dy, col) in pixels {
        let lx = cx + dx;
        let ly = cy + dy;
        if cove_water_mask(lx, ly) {
            fb.blend_opaque_pixel(ox + lx, oy + ly, col, a_body);
        }
    }
}

fn draw_reef_crab(
    fb: &mut Framebuffer,
    ox: i32,
    oy: i32,
    cx: i32,
    cy: i32,
    tod: TimeOfDay,
    step: usize,
) {
    let r_hi = tint_rgb(REEF_ORANGE_HI, tod);
    let r_mid = tint_rgb(REEF_ORANGE, tod);
    let r_lo = tint_rgb(TERRACOTTA, tod);
    let w = tint_rgb(CREAM_PAPER, tod);
    let claw_dy = if step == 1 { -1 } else { 0 };
    for dx in -4..=4 {
        if cove_water_mask(cx + dx, cy + 2) {
            fb.blend_opaque_pixel(ox + cx + dx, oy + cy + 2, [0x36, 0x3C, 0x52], 0.36);
        }
    }
    let pts: [(i32, i32, [u8; 3]); 33] = [
        (-2, -3, INK_PLUM),
        (-2, -2, w),
        (2, -3, INK_PLUM),
        (2, -2, w),
        (-5, -2 + claw_dy, r_hi),
        (-4, -3 + claw_dy, r_hi),
        (-4, -1, r_mid),
        (5, -2 - claw_dy, r_hi),
        (4, -3 - claw_dy, r_hi),
        (4, -1, r_mid),
        (-2, -1, r_hi),
        (-1, -1, r_hi),
        (0, -1, r_hi),
        (1, -1, r_hi),
        (2, -1, r_mid),
        (-3, 0, r_mid),
        (-2, 0, r_hi),
        (-1, 0, r_hi),
        (0, 0, r_mid),
        (1, 0, r_mid),
        (2, 0, r_mid),
        (3, 0, r_lo),
        (-2, 1, r_lo),
        (-1, 1, r_mid),
        (0, 1, r_lo),
        (1, 1, r_lo),
        (2, 1, r_lo),
        (-4, 1, r_lo),
        (-5, 2, r_lo),
        (-3, 2, r_lo),
        (4, 1, r_lo),
        (5, 2, r_lo),
        (3, 2, r_lo),
    ];
    for (dx, dy, col) in pts {
        let lx = cx + dx;
        let ly = cy + dy;
        if cove_water_mask(lx, ly) {
            fb.blend_opaque_pixel(ox + lx, oy + ly, col, 0.96);
        }
    }
}

fn draw_starfish(
    fb: &mut Framebuffer,
    ox: i32,
    oy: i32,
    cx: i32,
    cy: i32,
    col_rgb: [u8; 3],
    tod: TimeOfDay,
) {
    let c = tint_rgb(col_rgb, tod);
    let hi = tint_rgb(HONEY_GLOW, tod);
    for (dx, dy) in [
        (0, 0),
        (-1, 0),
        (1, 0),
        (0, -1),
        (-2, 0),
        (2, 0),
        (-1, 1),
        (1, 1),
        (0, -2),
    ] {
        if cove_water_mask(cx + dx, cy + dy) {
            fb.blend_opaque_pixel(
                ox + cx + dx,
                oy + cy + dy,
                if dx == 0 && dy == 0 { hi } else { c },
                0.90,
            );
        }
    }
}

fn draw_water_surface_and_tiny_life(
    fb: &mut Framebuffer,
    ox: i32,
    oy: i32,
    tod: TimeOfDay,
    t: f64,
) {
    let foam = tint_rgb(WATER_FOAM, tod);
    let glint = match tod {
        TimeOfDay::Morning | TimeOfDay::Day => [0xF2, 0xFC, 0xFA],
        TimeOfDay::Evening => HONEY_GLOW,
        TimeOfDay::Night => WATER_FOAM,
    };
    let wave_shift = (t * 2.4) as f32;
    let glint_tick = (t * 3.0) as i32;

    for lx in 18..121 {
        let ly = 43 + (0.5 * (lx as f32 * 0.14 + wave_shift).sin()).round() as i32;
        if cove_water_mask(lx, ly) {
            let a = if (lx + glint_tick).rem_euclid(9) < 5 {
                0.56
            } else {
                0.28
            };
            fb.blend_opaque_pixel(ox + lx, oy + ly, foam, a);
        }
        if cove_water_mask(lx, ly + 1) && (lx - glint_tick).rem_euclid(13) < 6 {
            fb.blend_opaque_pixel(ox + lx, oy + ly + 1, glint, 0.34);
        }
    }

    // Gentle lapping shore foam along right sandy cliff edge & left tidepool rock
    let foam_pulse = (0.90 + 0.10 * (t * 2.2).sin()) as f32;
    for lx in 111..123 {
        let a = 0.72 * (1.0 - (lx as f32 - 117.0).abs() / 7.0) * foam_pulse;
        if cove_water_mask(lx, 44) {
            fb.blend_opaque_pixel(ox + lx, oy + 44, foam, a);
        }
        if cove_water_mask(lx, 45) {
            fb.blend_opaque_pixel(ox + lx, oy + 45, foam, a * 0.48);
        }
    }
    for lx in 18..27 {
        let a = 0.58 * (1.0 - (lx as f32 - 22.0).abs() / 5.5) * foam_pulse;
        if cove_water_mask(lx, 44) {
            fb.blend_opaque_pixel(ox + lx, oy + 44, foam, a);
        }
    }

    // Tiny darting colorful micro reef fish weaving through the canyon
    let darts: [(i32, i32, [u8; 3], f64); 6] = [
        (56, 63, REEF_ROSE_HI, 0.0),
        (89, 64, REEF_ORANGE_HI, 1.3),
        (95, 68, WATER_FOAM, 2.5),
        (76, 75, REEF_ORANGE_HI, 3.7),
        (82, 76, AMBER_GOLD, 4.9),
        (64, 73, WATER_FOAM, 5.8),
    ];
    for (bx, by, col, phase) in darts {
        let c = tint_rgb(col, tod);
        let dx = bx + ((t * 0.9 + phase).sin() * 4.0).round() as i32;
        if cove_water_mask(dx, by) {
            fb.blend_opaque_pixel(ox + dx, oy + by, c, 0.78);
        }
        if cove_water_mask(dx + 1, by) {
            fb.blend_opaque_pixel(ox + dx + 1, oy + by, c, 0.52);
        }
    }

    // Rising pearl air bubbles drifting upward toward the sunlit turquoise surface
    let bubble_streams: [(i32, i32, i32, f64); 3] = [
        (34, 62, 16, 0.0),
        (73, 75, 22, 1.4),
        (109, 68, 16, 2.7),
    ];
    for (bx, base_y, span, phase) in bubble_streams {
        for b_idx in 0..3 {
            let cyc = (t * 4.5 + phase + (b_idx as f64) * 3.1) % (span as f64);
            let ly = base_y - (cyc as i32);
            let lx = bx + ((cyc * 0.55).sin() * 1.1).round() as i32;
            if cove_water_mask(lx, ly) {
                fb.blend_opaque_pixel(ox + lx, oy + ly, glint, 0.74);
            }
        }
    }
}
