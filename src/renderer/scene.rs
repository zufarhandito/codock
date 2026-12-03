use crate::assets::sprite::apply_time_tint;
use crate::assets::AssetBank;
use crate::core::biome::BiomeId;
use crate::core::fishing::FishingPhase;
use crate::core::state::{GameState, TimeOfDay, UiMode, WeatherKind};
use crate::renderer::font;
use crate::renderer::palette;
use crate::renderer::ui::{HitRect, UiAction};
use crate::renderer::Framebuffer;

pub const MIN_W: u32 = 180;
pub const MIN_H: u32 = 90;

/// Render the modular organic 180x90 diorama for the active biome at logical offset `(ox, oy)`.
///
/// Edge design:
/// - Top, Left, and Right edges are 100% organic (layered mountains/karst cliffs, swaying trees/bamboo/reeds,
///   mossy boulders, floating sky celestials — ZERO rectangular box crop!).
/// - Bottom edge rests flat and grounded cleanly on top of the Windows taskbar.
pub fn render_diorama(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    ox: i32,
    oy: i32,
    hits: &mut Vec<HitRect>,
    allow_peek_toolbar: bool,
) {
    let biome = state.active_biome();
    if biome == BiomeId::MapleVale {
        crate::renderer::maple_vale::render_maple_vale_diorama(
            fb,
            assets,
            state,
            ox,
            oy,
            hits,
            allow_peek_toolbar,
        );
        return;
    }
    if biome == BiomeId::FrostpineValley {
        crate::renderer::frostpine_valley::render_frostpine_valley_diorama(
            fb,
            assets,
            state,
            ox,
            oy,
            hits,
            allow_peek_toolbar,
        );
        return;
    }
    let biome_def = biome.def();
    let tod = state.current_time_of_day();
    let weather = state.effective_weather();
    let frenzy = state.is_frenzy_active();
    let t = state.anim_time;

    // -------------------------------------------------------------------------
    // Layer 0 — Floating Sky Celestials & Drifting Clouds (NO sky rectangle!)
    // Placed BEFORE mountains so sunrise/sunset peeks organically over the valley!
    // -------------------------------------------------------------------------
    let celestials = assets.get("scenery_sky_celestials");
    let clouds = assets.get("scenery_sky_cloud");

    match biome {
        BiomeId::CozyRiverbank => match tod {
            TimeOfDay::Morning => {
                // Warm sunrise sun peeking inside the off-center left-mid rocky river gorge (FULL BRIGHT)
                fb.blit_sprite(celestials, 0, ox + 38, oy + 23, None);
                let c1_x = ox + 30 + ((t * 0.20).sin() * 5.0).round() as i32;
                let c2_x = ox + 74 + ((t * 0.16).cos() * 6.0).round() as i32;
                fb.blit_sprite(clouds, 0, c1_x, oy + 2, Some(tod));
                fb.blit_sprite(clouds, 1, c2_x, oy + 6, Some(tod));
            }
            TimeOfDay::Day => {
                let c1_x = ox + 32 + ((t * 0.20).sin() * 6.0).round() as i32;
                let c2_x = ox + 74 + ((t * 0.15).cos() * 6.0).round() as i32;
                fb.blit_sprite(clouds, 0, c1_x, oy + 2, None);
                fb.blit_sprite(clouds, 1, c2_x, oy + 6, None);
            }
            TimeOfDay::Evening => {
                fb.blit_sprite(celestials, 1, ox + 38, oy + 25, None);
                let c1_x = ox + 29 + ((t * 0.18).sin() * 5.0).round() as i32;
                let c2_x = ox + 73 + ((t * 0.14).cos() * 6.0).round() as i32;
                fb.blit_sprite(clouds, 0, c1_x, oy + 3, Some(tod));
                fb.blit_sprite(clouds, 1, c2_x, oy + 7, Some(tod));
            }
            TimeOfDay::Night => {
                let moon_frame = 2 + (((t * 1.2) as usize) % 2);
                fb.blit_sprite(celestials, moon_frame, ox + 42, oy + 3, None);
                let stars: [(i32, i32, usize); 5] = [
                    (18, 12, 0),
                    (72, 7, 1),
                    (88, 11, 2),
                    (126, 8, 1),
                    (140, 14, 0),
                ];
                let twinkle_tick = (t * 2.0) as usize;
                for (sx, sy, phase) in stars {
                    let st = (twinkle_tick + phase) % 4;
                    if st == 0 {
                        fb.put_pixel(ox + sx, oy + sy, palette::CREAM_PAPER);
                    } else if st == 1 || st == 2 {
                        fb.put_pixel(ox + sx, oy + sy, palette::HONEY_GLOW);
                    }
                }
            }
        },
        BiomeId::BambooMistGorge => match tod {
            TimeOfDay::Morning => {
                // Warm golden morning sun rising over the open karst valley gap (FULL BRIGHT)
                fb.blit_sprite(celestials, 0, ox + 98, oy + 17, None);
                let c1_x = ox + 74 + ((t * 0.18).sin() * 6.0).round() as i32;
                fb.blit_sprite(clouds, 0, c1_x, oy + 4, Some(tod));
            }
            TimeOfDay::Day => {
                // Single crisp cloud drifting peacefully across the open karst sky vista
                let c1_x = ox + 78 + ((t * 0.16).sin() * 7.0).round() as i32;
                fb.blit_sprite(clouds, 0, c1_x, oy + 4, None);
            }
            TimeOfDay::Evening => {
                // Golden-coral sunset glowing behind the open karst saddle (FULL BRIGHT)
                fb.blit_sprite(celestials, 1, ox + 100, oy + 19, None);
                let c1_x = ox + 76 + ((t * 0.15).sin() * 6.0).round() as i32;
                fb.blit_sprite(clouds, 0, c1_x, oy + 5, Some(tod));
            }
            TimeOfDay::Night => {
                // Luminous crescent moon & twinkling stars floating cleanly in the open karst valley!
                let moon_frame = 2 + (((t * 1.2) as usize) % 2);
                fb.blit_sprite(celestials, moon_frame, ox + 90, oy + 4, None);
                let stars: [(i32, i32, usize); 6] = [
                    (54, 10, 0),
                    (74, 7, 1),
                    (116, 6, 2),
                    (128, 12, 1),
                    (138, 8, 0),
                    (66, 14, 2),
                ];
                let twinkle_tick = (t * 2.0) as usize;
                for (sx, sy, phase) in stars {
                    let st = (twinkle_tick + phase) % 4;
                    if st == 0 {
                        fb.put_pixel(ox + sx, oy + sy, palette::CREAM_PAPER);
                    } else if st == 1 || st == 2 {
                        fb.put_pixel(ox + sx, oy + sy, palette::HONEY_GLOW);
                    }
                }
            }
        },
        BiomeId::CoralCove => match tod {
            TimeOfDay::Morning => {
                // Warm golden tropical sunrise hovering above the distant coral atoll
                fb.blit_sprite(celestials, 0, ox + 64, oy + 18, None);
                let c1_x = ox + 36 + ((t * 0.18).sin() * 5.0).round() as i32;
                let c2_x = ox + 88 + ((t * 0.14).cos() * 6.0).round() as i32;
                fb.blit_sprite(clouds, 0, c1_x, oy + 4, Some(tod));
                fb.blit_sprite(clouds, 1, c2_x, oy + 8, Some(tod));
            }
            TimeOfDay::Day => {
                let c1_x = ox + 40 + ((t * 0.18).sin() * 6.0).round() as i32;
                let c2_x = ox + 88 + ((t * 0.14).cos() * 6.0).round() as i32;
                fb.blit_sprite(clouds, 0, c1_x, oy + 5, None);
                fb.blit_sprite(clouds, 1, c2_x, oy + 9, None);
            }
            TimeOfDay::Evening => {
                fb.blit_sprite(celestials, 1, ox + 66, oy + 20, None);
                let c1_x = ox + 28 + ((t * 0.15).sin() * 5.0).round() as i32;
                fb.blit_sprite(clouds, 0, c1_x, oy + 6, Some(tod));
            }
            TimeOfDay::Night => {
                let moon_frame = 2 + (((t * 1.2) as usize) % 2);
                fb.blit_sprite(celestials, moon_frame, ox + 68, oy + 5, None);
                let stars: [(i32, i32, usize); 6] = [
                    (26, 9, 0),
                    (42, 6, 1),
                    (54, 13, 2),
                    (94, 8, 1),
                    (108, 12, 0),
                    (82, 16, 2),
                ];
                let twinkle_tick = (t * 2.0) as usize;
                for (sx, sy, phase) in stars {
                    let st = (twinkle_tick + phase) % 4;
                    if st == 0 {
                        fb.put_pixel(ox + sx, oy + sy, palette::CREAM_PAPER);
                    } else if st == 1 || st == 2 {
                        fb.put_pixel(ox + sx, oy + sy, palette::HONEY_GLOW);
                    }
                }
            }
        },
        BiomeId::MapleVale | BiomeId::FrostpineValley => unreachable!(),
    }

    // Reusable atmospheric mist assets (used in Misty weather + subtle gorge valley mist)
    let is_misty = weather == WeatherKind::Misty;
    let has_ambient_mist = biome_def.ambient_mist;
    let mist_tall = assets.get("fx_mist_bank_tall");
    let mist_low = assets.get("fx_mist_bank_low");
    let mist_wisp = assets.get("fx_mist_wisp_near");
    let mist_f0 = ((t * 0.7) as usize) % mist_tall.frames.max(1);
    let mist_f1 = (((t * 0.6) as usize) + 1) % mist_low.frames.max(1);
    let mist_d1 = ((t * 0.22).sin() * 4.0).round() as i32;
    let mist_d2 = ((t * 0.30 + 1.4).sin() * 5.0).round() as i32;
    let mist_d3 = ((t * 0.38 + 2.7).sin() * 6.0).round() as i32;
    let mist_d4 = ((t * 0.48 + 4.1).sin() * 7.0).round() as i32;

    // -------------------------------------------------------------------------
    // Layer 1 — Far Vista: Biome Mountains / Asymmetric Karst Valley Peaks (180x44 at (0, 14))
    // -------------------------------------------------------------------------
    let mountains_sheet = assets.get(biome_def.mountains_sprite);
    if is_misty {
        if biome == BiomeId::CoralCove {
            // Distant palm islet veiled in organic coastal sea-fog strictly above the waterline (y <= 43).
            // Positioned inside x=22..156 & y>=34 so each mist sprite's own curved billow contour forms the silhouette!
            fb.blit_sprite_aerial_haze(mountains_sheet, 0, ox, oy + 14, tod, 0.85);
            fb.blit_mist_translucent_clamped(
                mist_low,
                mist_f0,
                ox + 26 + mist_d1,
                oy + 34,
                0.76,
                tod,
                false,
                true,
                ox,
                oy,
                43,
            );
            fb.blit_mist_translucent_clamped(
                mist_wisp,
                mist_f1,
                ox + 68 - mist_d1,
                oy + 35,
                0.72,
                tod,
                true,
                true,
                ox,
                oy,
                43,
            );
        } else {
            fb.blit_sprite_aerial_haze(mountains_sheet, 0, ox, oy + 14, tod, 1.08);
            // Mist Plane 1 — Far valley & mountain foothill blanket (BEHIND back grove, cliff & riverbank!)
            fb.blit_mist_translucent(
                mist_low,
                mist_f1,
                ox + 54 - mist_d1,
                oy + 21,
                0.68,
                tod,
                true,
                false,
                ox,
                oy,
            );
            fb.blit_mist_translucent(
                mist_tall,
                mist_f0,
                ox + 18 + mist_d1,
                oy + 27,
                0.92,
                tod,
                false,
                true,
                ox,
                oy,
            );
            fb.blit_mist_translucent(
                mist_tall,
                mist_f1,
                ox + 78 - mist_d1,
                oy + 25,
                0.88,
                tod,
                true,
                true,
                ox,
                oy,
            );
            fb.blit_mist_translucent(
                mist_low,
                mist_f0,
                ox + 40 + mist_d1,
                oy + 35,
                0.95,
                tod,
                false,
                true,
                ox,
                oy,
            );
        }
    } else if has_ambient_mist {
        // Bamboo Mist Gorge keeps a gentle serene valley veil around distant karst peaks even on Sunny days!
        fb.blit_sprite_aerial_haze(mountains_sheet, 0, ox, oy + 14, tod, 0.34);
        fb.blit_mist_translucent(
            mist_low,
            mist_f0,
            ox + 58 + mist_d1,
            oy + 33,
            0.48,
            tod,
            false,
            false,
            ox,
            oy,
        );
        fb.blit_mist_translucent(
            mist_wisp,
            mist_f1,
            ox + 94 - mist_d1,
            oy + 37,
            0.46,
            tod,
            true,
            false,
            ox,
            oy,
        );
    } else {
        fb.blit_sprite(mountains_sheet, 0, ox, oy + 14, Some(tod));
    }

    // -------------------------------------------------------------------------
    // Layer 2 & 3 — Multi-Depth Modular Biome Scenery, Foliage & Lush Undergrowth
    // -------------------------------------------------------------------------
    let tree_sheet = assets.get("scenery_tree_cozy");
    let pine_sheet = assets.get("scenery_tree_pine");
    let bamboo_sheet = assets.get("scenery_bamboo");
    let reeds_sheet = assets.get("scenery_reeds");
    let bush_sheet = assets.get("scenery_bush_lush");

    let wind = if weather == WeatherKind::Breezy {
        1.65
    } else {
        1.0
    };
    let left_pine_f = (((t * 1.3 * wind) as usize) + 1) % pine_sheet.frames.max(1);
    let right_pine_f = (((t * 1.2 * wind) as usize) + 3) % pine_sheet.frames.max(1);
    let left_tree_f = ((t * 1.4 * wind) as usize) % tree_sheet.frames.max(1);
    let right_tree_f = (((t * 1.25 * wind) as usize) + 2) % tree_sheet.frames.max(1);
    let bamboo_f = (((t * 1.6 * wind) as usize) + 1) % bamboo_sheet.frames.max(1);
    let left_reeds_f = ((t * 2.0 * wind) as usize) % reeds_sheet.frames.max(1);
    let mid_reeds_f = (((t * 1.9 * wind) as usize) + 1) % reeds_sheet.frames.max(1);
    let right_reeds_f = (((t * 2.15 * wind) as usize) + 2) % reeds_sheet.frames.max(1);
    let bush_a_f = ((t * 1.3 * wind) as usize) % bush_sheet.frames.max(1);
    let bush_b_f = (((t * 1.15 * wind) as usize) + 1) % bush_sheet.frames.max(1);

    match biome {
        BiomeId::CozyRiverbank => {
            // Layer 2 — Riverbank base & winding gorge
            fb.blit_sprite(assets.get(biome_def.bg_sprite), 0, ox, oy, Some(tod));

            // Layer 3a — Back pine conifers (softly veiled in deep forest fog when Misty!)
            if is_misty {
                fb.blit_sprite_aerial_haze(pine_sheet, left_pine_f, ox + 14, oy + 11, tod, 0.38);
                fb.blit_sprite_aerial_haze(pine_sheet, right_pine_f, ox + 119, oy + 15, tod, 0.38);

                // Mist Plane 2 — Mid-forest translucent veil between back pines & front trees/reeds
                fb.blit_mist_translucent(
                    mist_low,
                    mist_f0,
                    ox + 2 + mist_d2,
                    oy + 34,
                    0.68,
                    tod,
                    false,
                    false,
                    ox,
                    oy,
                );
                fb.blit_mist_translucent(
                    mist_low,
                    mist_f1,
                    ox + 86 - mist_d2,
                    oy + 33,
                    0.66,
                    tod,
                    true,
                    false,
                    ox,
                    oy,
                );
                fb.blit_mist_translucent(
                    mist_wisp,
                    mist_f0,
                    ox + 126 + mist_d2,
                    oy + 36,
                    0.62,
                    tod,
                    false,
                    false,
                    ox,
                    oy,
                );
            } else {
                fb.blit_sprite(pine_sheet, left_pine_f, ox + 14, oy + 11, Some(tod));
                fb.blit_sprite(pine_sheet, right_pine_f, ox + 119, oy + 15, Some(tod));
            }

            // Layer 3b — Front lush trees, bamboo, shrubs & reeds
            fb.blit_sprite(tree_sheet, left_tree_f, ox + 1, oy + 17, Some(tod));
            fb.blit_sprite(bush_sheet, bush_a_f, ox + 18, oy + 41, Some(tod));
            fb.blit_sprite(reeds_sheet, left_reeds_f, ox + 25, oy + 35, Some(tod));

            fb.blit_sprite(bush_sheet, bush_b_f, ox + 85, oy + 40, Some(tod));
            fb.blit_sprite(reeds_sheet, mid_reeds_f, ox + 99, oy + 35, Some(tod));
            fb.blit_sprite(bamboo_sheet, bamboo_f, ox + 135, oy + 14, Some(tod));
            fb.blit_sprite(tree_sheet, right_tree_f, ox + 146, oy + 19, Some(tod));
            fb.blit_sprite(reeds_sheet, right_reeds_f, ox + 113, oy + 35, Some(tod));
            fb.blit_sprite(bush_sheet, bush_a_f, ox + 152, oy + 43, Some(tod));
        }
        BiomeId::BambooMistGorge => {
            // Depth Plane 2a — Shaded Back Bamboo Thicket (tucked inward for open top-left sky!)
            // + Reusable Animated 4-Frame Waterfall Cliff
            let grove_back = assets.get("scenery_bamboo_grove_back");
            let waterfall = assets.get("scenery_waterfall_cliff");
            let wf_frame = ((t * 6.0) as usize) % waterfall.frames.max(1);
            let back_haze = if is_misty { 0.46 } else { 0.16 };

            fb.blit_sprite_aerial_haze(grove_back, 0, ox + 12, oy + 3, tod, back_haze);
            if is_misty {
                fb.blit_sprite_aerial_haze(waterfall, wf_frame, ox + 42, oy + 19, tod, 0.24);
            } else {
                fb.blit_sprite(waterfall, wf_frame, ox + 42, oy + 19, Some(tod));
            }

            // Mist Plane 2 — Mid-Depth Forest & Cliff Mist weaving BEHIND midground bamboo & grass!
            let mid_mist_density = if is_misty { 0.78 } else { 0.36 };
            fb.blit_mist_translucent(
                mist_low,
                mist_f0,
                ox + 8 + mist_d2,
                oy + 36,
                mid_mist_density,
                tod,
                false,
                false,
                ox,
                oy,
            );
            fb.blit_mist_translucent(
                mist_wisp,
                mist_f1,
                ox + 42 + mist_d2 / 2,
                oy + 41,
                if is_misty { 0.68 } else { 0.34 },
                tod,
                false,
                false,
                ox,
                oy,
            );
            fb.blit_mist_translucent(
                mist_low,
                mist_f1,
                ox + 84 - mist_d2,
                oy + 37,
                mid_mist_density,
                tod,
                true,
                false,
                ox,
                oy,
            );

            // Depth Plane 3a — Tapered Mossy Shoreline Bank + Silky Smooth Crystal-Clear Spring Water!
            fb.blit_sprite(assets.get(biome_def.bg_sprite), 0, ox, oy, Some(tod));
            render_crystal_clear_spring_water(fb, ox, oy, tod, t);

            // Depth Plane 3b — Staggered Tall Swaying Bamboo Stands (inward pyramid silhouette)
            // + Curved Reusable Leaning Young Bamboo on BOTH outer edges (zero boxy vertical borders!)
            let bamboo_tall = assets.get("scenery_bamboo_tall");
            let bamboo_lean = assets.get("scenery_bamboo_leaning");
            let bt_f0 = ((t * 1.35 * wind) as usize) % bamboo_tall.frames.max(1);
            let bt_f1 = (((t * 1.20 * wind) as usize) + 2) % bamboo_tall.frames.max(1);
            let bt_f2 = (((t * 1.45 * wind) as usize) + 1) % bamboo_tall.frames.max(1);
            let bl_f0 = ((t * 1.30 * wind) as usize) % bamboo_lean.frames.max(1);
            let bl_f1 = (((t * 1.20 * wind) as usize) + 1) % bamboo_lean.frames.max(1);

            // Left grove hero stands (stepped heights -> open top-left workspace!)
            fb.blit_sprite(bamboo_tall, bt_f0, ox + 15, oy + 2, Some(tod));
            fb.blit_sprite_flipped(bamboo_tall, bt_f1, ox + 28, oy + 6, Some(tod), true);
            // Right asymmetric airy bamboo cluster (keeps x=78..139 WIDE OPEN!)
            fb.blit_sprite_flipped(bamboo_tall, bt_f2, ox + 139, oy + 7, Some(tod), true);
            fb.blit_sprite(bamboo_tall, bt_f0, ox + 150, oy + 2, Some(tod));

            // Organic curving young bamboo softening BOTH outer silhouettes
            fb.blit_sprite(bamboo_lean, bl_f0, ox + 3, oy + 26, Some(tod));
            fb.blit_sprite_flipped(bamboo_lean, bl_f1, ox + 160, oy + 28, Some(tod), true);

            // Depth Plane 3c — LUSH RIMBUN UNDERGROWTH (Reusable bushes, reeds, grass tufts, ferns & shoots!)
            let grass_sheet = assets.get("scenery_grass_undergrowth");
            let fern_sheet = assets.get("scenery_fern_clump");
            let shoot_sheet = assets.get("scenery_bamboo_shoot");
            let grass_f0 = ((t * 1.6 * wind) as usize) % grass_sheet.frames.max(1);
            let grass_f1 = (((t * 1.5 * wind) as usize) + 1) % grass_sheet.frames.max(1);
            let fern_f0 = ((t * 1.5 * wind) as usize) % fern_sheet.frames.max(1);
            let fern_f1 = (((t * 1.4 * wind) as usize) + 1) % fern_sheet.frames.max(1);

            // Back bush & reed silhouettes anchoring bamboo roots and organic outer shoulders
            fb.blit_sprite(bush_sheet, bush_a_f, ox + 5, oy + 45, Some(tod));
            fb.blit_sprite(bush_sheet, bush_b_f, ox + 19, oy + 42, Some(tod));
            fb.blit_sprite(reeds_sheet, left_reeds_f, ox + 34, oy + 34, Some(tod));
            fb.blit_sprite(reeds_sheet, mid_reeds_f, ox + 77, oy + 34, Some(tod));
            fb.blit_sprite(bush_sheet, bush_b_f, ox + 83, oy + 41, Some(tod));
            fb.blit_sprite(reeds_sheet, right_reeds_f, ox + 104, oy + 35, Some(tod));
            fb.blit_sprite(bush_sheet, bush_a_f, ox + 112, oy + 41, Some(tod));
            fb.blit_sprite(reeds_sheet, left_reeds_f, ox + 132, oy + 35, Some(tod));
            fb.blit_sprite(bush_sheet, bush_b_f, ox + 144, oy + 43, Some(tod));
            fb.blit_sprite(bush_sheet, bush_a_f, ox + 154, oy + 47, Some(tod));

            // Dense rimbun grass + wildflowers + ferns carpeting the mossy shoreline
            fb.blit_sprite(grass_sheet, grass_f0, ox + 10, oy + 47, Some(tod));
            fb.blit_sprite(grass_sheet, grass_f1, ox + 28, oy + 46, Some(tod));
            fb.blit_sprite(grass_sheet, grass_f0, ox + 79, oy + 45, Some(tod));
            fb.blit_sprite(grass_sheet, grass_f1, ox + 101, oy + 46, Some(tod));
            fb.blit_sprite(grass_sheet, grass_f0, ox + 123, oy + 46, Some(tod));
            fb.blit_sprite(grass_sheet, grass_f1, ox + 146, oy + 47, Some(tod));

            fb.blit_sprite(fern_sheet, fern_f0, ox + 13, oy + 46, Some(tod));
            fb.blit_sprite_flipped(fern_sheet, fern_f1, ox + 37, oy + 45, Some(tod), true);
            fb.blit_sprite(fern_sheet, fern_f1, ox + 88, oy + 44, Some(tod));
            fb.blit_sprite_flipped(fern_sheet, fern_f0, ox + 117, oy + 45, Some(tod), true);
            fb.blit_sprite(fern_sheet, fern_f0, ox + 141, oy + 46, Some(tod));

            // Sprouting young bamboo shoots near bamboo roots
            fb.blit_sprite(shoot_sheet, 0, ox + 23, oy + 46, Some(tod));
            fb.blit_sprite(shoot_sheet, 0, ox + 137, oy + 48, Some(tod));
        }
        BiomeId::CoralCove => {
            // Sunlit turquoise-to-navy ocean canyon, receding deep reef fog, gliding Manta Ray,
            // golden-sand floor, super-abundant multi-layer left & right coral reef walls,
            // swaying emerald kelp, leaning palm tree, pulsing squid, plump reef fish & red crab!
            crate::renderer::coral_cove::render_coral_cove_environment(
                fb, assets, ox, oy, tod, wind, t,
            );
        }
        BiomeId::MapleVale | BiomeId::FrostpineValley => {}
    }

    // -------------------------------------------------------------------------
    // Layer 4 — Animated Water Surface (Riverbank calm ripples vs Bamboo Gorge floating lily pads)
    // + Weather Ripples + Frenzy School + Jumping Fish!
    // -------------------------------------------------------------------------
    match biome {
        BiomeId::CozyRiverbank => {
            let water_frame = ((t * 2.0) as usize) % 4;
            fb.blit_sprite(
                assets.get("scenery_river_water"),
                water_frame,
                ox,
                oy + 54,
                Some(tod),
            );
            render_river_bend_shimmer(fb, ox, oy, tod, t);
        }
        BiomeId::BambooMistGorge => {
            // Reusable 2-frame bobbing lily pads & lotus bud floating ABOVE their underwater shadow!
            let lily_sheet = assets.get("scenery_lily_pad");
            let lily_f = ((t * 1.4) as usize) % lily_sheet.frames.max(1);
            fb.blit_sprite(lily_sheet, lily_f, ox + 93, oy + 72, Some(tod));
        }
        BiomeId::CoralCove | BiomeId::MapleVale | BiomeId::FrostpineValley => {
            // Surface waves, lapping coastal foam, darting micro reef fish & rising pearl bubbles
            // are already rendered seamlessly inside `render_coral_cove_environment`.
        }
    }

    // Gentle animated water reflection shimmer waves on Cozy Riverbank
    if biome == BiomeId::CozyRiverbank {
        let (refl_rgb, refl_a): ([u8; 3], f32) = match tod {
            TimeOfDay::Morning => ([0xF4, 0xDB, 0xB8], 0.24),
            TimeOfDay::Day => ([0xCB, 0xE3, 0xE6], 0.22),
            TimeOfDay::Evening => ([0xF0, 0xB9, 0x54], 0.26),
            TimeOfDay::Night => ([0x8A, 0xB8, 0xCC], 0.20),
        };
        const SHIMMER_BANDS: [(i32, i32, i32, f64); 6] = [
            (22, 62, 16, 0.0),
            (86, 65, 22, 1.1),
            (40, 71, 20, 2.2),
            (102, 74, 18, 3.0),
            (26, 80, 18, 4.1),
            (74, 82, 24, 5.2),
        ];
        for (sx, sy, slen, ph) in SHIMMER_BANDS {
            let shift = ((t * 1.4 + ph).sin() * 2.2).round() as i32;
            let pulse = (0.65 + 0.35 * (t * 2.1 + ph).cos()) as f32;
            for i in 0..slen {
                let edge_fade = if i == 0 || i == slen - 1 { 0.45 } else { 1.0 };
                fb.blend_opaque_pixel(ox + sx + shift + i, oy + sy, refl_rgb, refl_a * pulse * edge_fade);
            }
        }
    }

    // Cozy Rain surface water rings (enhanced double-ring ripples + splash rebound!)
    if weather == WeatherKind::CozyRain {
        let rain_rings: [(i32, i32, f64); 5] = if biome == BiomeId::CoralCove {
            [
                (34, 45, 0.0),
                (58, 46, 0.38),
                (84, 45, 0.76),
                (104, 46, 1.14),
                (122, 45, 1.52),
            ]
        } else {
            [
                (28, 72, 0.0),
                (66, 78, 0.35),
                (94, 66, 0.70),
                (118, 74, 1.05),
                (142, 79, 1.40),
            ]
        };
        let ring_tint = if tod == TimeOfDay::Night {
            [0xA4u8, 0xC8, 0xD6]
        } else {
            [0xCB, 0xE3, 0xE6]
        };
        for (rx, ry, offset) in rain_rings {
            let phase = ((t * 2.4 + offset) % 1.0) * 3.0;
            let step = phase as i32;
            let half = 2 + step * 2;
            let col = if step == 0 {
                palette::CREAM_PAPER
            } else {
                palette::WATER_FOAM
            };
            // Primary expanding oval ring
            fb.fill_rect(ox + rx - half, oy + ry, 2, 1, col);
            fb.fill_rect(ox + rx + half - 1, oy + ry, 2, 1, col);
            // Soft outer translucent wave halo
            for dx in -(half + 1)..=(half + 1) {
                if dx.abs() >= half - 1 {
                    fb.blend_opaque_pixel(ox + rx + dx, oy + ry + 1, ring_tint, 0.32);
                    fb.blend_opaque_pixel(ox + rx + dx, oy + ry - 1, ring_tint, 0.22);
                }
            }
            // Inner secondary ring + vertical splash crown on impact
            if step == 0 {
                fb.put_pixel(ox + rx, oy + ry - 1, palette::CREAM_PAPER);
                fb.put_pixel(ox + rx, oy + ry - 2, palette::WATER_FOAM);
            } else if step == 1 {
                fb.blend_opaque_pixel(ox + rx - 2, oy + ry, ring_tint, 0.45);
                fb.blend_opaque_pixel(ox + rx + 2, oy + ry, ring_tint, 0.45);
            }
        }
    }

    // River Frenzy shimmering golden-foam school ripples in the casting zone!
    if frenzy {
        let f_tick = (t * 6.0) as i32;
        let school_pts: [(i32, i32, i32); 4] = if biome == BiomeId::CoralCove {
            [(46, 46, 0), (62, 48, 1), (78, 46, 2), (94, 48, 3)]
        } else {
            [(24, 62, 0), (38, 69, 1), (31, 74, 2), (46, 65, 3)]
        };
        for (sx, sy, ph) in school_pts {
            let step = (f_tick + ph) % 4;
            let col = if step == 0 {
                palette::HONEY_GLOW
            } else if step == 1 {
                palette::AMBER_GOLD
            } else {
                palette::WATER_FOAM
            };
            let len = if step < 2 { 5 } else { 3 };
            let dx = if (step % 2) == 0 { 0 } else { 1 };
            fb.fill_rect(ox + sx + dx, oy + sy, len, 1, col);
            if step == 0 {
                fb.put_pixel(ox + sx + 2, oy + sy - 1, palette::CREAM_PAPER);
            }
        }
    }

    // Occasional jumping river fish arcing above calm water surface
    if let Some(fj) = state.wildlife.fish_jump {
        fb.blit_sprite_flipped(
            assets.get("fx_fish_jump"),
            fj.frame_index(),
            ox + fj.x,
            oy + fj.y,
            Some(tod),
            fj.flip_x,
        );
    }

    // -------------------------------------------------------------------------
    // Layer 5 — Dynamic Weather Particles (Leaves, Cozy Rain, Soft Pixel Mist)
    // -------------------------------------------------------------------------
    let leaf_sheet = assets.get("fx_leaf");
    let leaf_count = if weather == WeatherKind::Breezy {
        4
    } else if biome == BiomeId::BambooMistGorge {
        3
    } else {
        1
    };
    let leaf_spd = if weather == WeatherKind::Breezy {
        14.0
    } else {
        8.0
    };
    let leaf_max_y = if biome == BiomeId::CoralCove { 41 } else { 52 };
    for li in 0..leaf_count {
        let off = (li as f64) * 47.0;
        let leaf_frame = (((t * 3.5) as usize) + li) % leaf_sheet.frames.max(1);
        let leaf_cycle = (t * leaf_spd + off) % 148.0;
        let leaf_x = ox + 150 - (leaf_cycle as i32);
        let base_y = 14 + (li as i32) * 9;
        let leaf_y =
            oy + base_y + (((t * 2.4 + off).sin() * 4.0) as i32) + ((leaf_cycle * 0.11) as i32);
        if leaf_x >= ox + 14 && leaf_x <= ox + 160 && leaf_y < oy + leaf_max_y {
            fb.blit_sprite(leaf_sheet, leaf_frame, leaf_x, leaf_y, Some(tod));
        }
    }

    if weather == WeatherKind::CozyRain {
        let rain = assets.get("fx_raindrop");
        let (rain_span, rain_max_y) = if biome == BiomeId::CoralCove {
            (46.0, 44)
        } else {
            (64.0, 58)
        };
        for i in 0..9 {
            let phase = (t * 74.0 + (i as f64) * 19.0) % rain_span;
            let rx =
                ox + 16 + ((i * 21 + ((t * 16.0) as usize)) % 146) as i32 - (phase * 0.35) as i32;
            let ry = oy + (phase as i32);
            if rx >= ox + 8 && rx < ox + 168 && ry < oy + rain_max_y {
                fb.blit_sprite(rain, 0, rx, ry, Some(tod));
            }
        }
    }

    if is_misty {
        if biome == BiomeId::CoralCove {
            // Coral Cove Coastal Sea-Mist — drifts exclusively ABOVE the sea surface (y <= 43),
            // using organic curved wisp silhouettes over the ocean horizon and soft haze over the cliff rim.
            fb.blit_mist_translucent_clamped(
                mist_wisp,
                mist_f0,
                ox + 25 + mist_d3,
                oy + 37,
                0.62,
                tod,
                false,
                true,
                ox,
                oy,
                43,
            );
            fb.blit_mist_translucent_clamped(
                mist_wisp,
                mist_f1,
                ox + 82 - mist_d3,
                oy + 36,
                0.66,
                tod,
                true,
                true,
                ox,
                oy,
                43,
            );
            fb.blit_mist_translucent_clamped(
                mist_low,
                mist_f0,
                ox + 100 + mist_d3,
                oy + 27,
                0.50,
                tod,
                false,
                false,
                ox,
                oy,
                43,
            );
        } else {
            // Mist Plane 3 — Wide rolling river-corridor fog hugging reeds & river surface
            // (BEHIND boat, angler, and foreground banks for rich 3D depth separation!)
            fb.blit_mist_translucent(
                mist_low,
                mist_f0,
                ox + mist_d3,
                oy + 44,
                0.78,
                tod,
                false,
                false,
                ox,
                oy,
            );
            fb.blit_mist_translucent(
                mist_low,
                mist_f1,
                ox + 58 - mist_d3,
                oy + 45,
                0.82,
                tod,
                true,
                false,
                ox,
                oy,
            );
            fb.blit_mist_translucent(
                mist_low,
                mist_f0,
                ox + 108 + mist_d3,
                oy + 44,
                0.74,
                tod,
                false,
                false,
                ox,
                oy,
            );
            fb.blit_mist_translucent(
                mist_low,
                mist_f1,
                ox + 22 - mist_d3,
                oy + 54,
                0.58,
                tod,
                true,
                false,
                ox,
                oy,
            );
            fb.blit_mist_translucent(
                mist_low,
                mist_f0,
                ox + 92 + mist_d3,
                oy + 55,
                0.55,
                tod,
                false,
                false,
                ox,
                oy,
            );
        }
    } else if has_ambient_mist {
        // Gentle waterfall spray mist wisp gliding behind the boat over the plunge pool!
        fb.blit_mist_translucent(
            mist_wisp,
            mist_f0,
            ox + 34 + mist_d3 / 2,
            oy + 46,
            0.34,
            tod,
            false,
            false,
            ox,
            oy,
        );
    }

    // -------------------------------------------------------------------------
    // Layer 6 — Modular Boat (Lv.1-3) OR Cliff-Seated Angler (Coral Cove), Rod, Line & Bobber
    // -------------------------------------------------------------------------
    let boat_dx: i32 = match biome {
        BiomeId::CozyRiverbank => 0,
        BiomeId::BambooMistGorge => 8,
        BiomeId::CoralCove | BiomeId::MapleVale | BiomeId::FrostpineValley => 0,
    };
    let has_boat = biome != BiomeId::CoralCove;
    let boat_frame = ((t * 2.0) as usize) % 2;
    let boat_bob = if has_boat { boat_frame as i32 } else { 0 };
    if has_boat {
        let boat_sprite_id = &state.cfg.boat_for_level(state.save.boat_level).sprite_id;
        fb.blit_sprite(
            assets.get(boat_sprite_id),
            boat_frame,
            ox + 48 + boat_dx,
            oy + 48,
            Some(tod),
        );
        // CPU "Shader-Style" Warm Radial Glow + Rippling Water Reflection for Lv.3 Lantern Boat!
        if state.save.boat_level >= 3 && matches!(tod, TimeOfDay::Evening | TimeOfDay::Night) {
            let flicker = (0.91 + 0.09 * (t * 4.7 + 0.6).sin()) as f32;
            let strength = if tod == TimeOfDay::Night { 0.42 } else { 0.22 };
            let lcx = ox + 52 + boat_dx;
            let lcy = oy + 58 + boat_bob;
            for dy in -18i32..=18 {
                for dx in -18i32..=18 {
                    let dist = ((dx * dx + dy * dy) as f32).sqrt();
                    if dist > 1.8 && dist < 18.0 {
                        let falloff = (1.0 - dist / 18.0).powf(1.7) * strength * flicker;
                        fb.blend_opaque_pixel(lcx + dx, lcy + dy, [0xF0, 0xB9, 0x54], falloff);
                    }
                }
            }
            let wave = ((t * 2.4).sin() * 1.1).round() as i32;
            for (ry, hw, a) in [(71, 4, 0.58f32), (73, 3, 0.42), (75, 2, 0.26)] {
                let s = if ry == 73 { -wave } else { wave };
                for dx in -hw..=hw {
                    fb.blend_opaque_pixel(
                        ox + 52 + boat_dx + s + dx,
                        oy + ry,
                        [0xFF, 0xE6, 0x94],
                        a * strength * 2.2,
                    );
                }
            }
        }
    }

    // Rod strip frame layout: 0..3 idle, 4..7 cast, 8..11 reel, 12..15 catch, 16..19 break (behind)
    let (char_id, char_fps, rod_state_base, rod_behind, rod_tip_local) = match &state.fishing.phase {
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
    let (char_x, char_y) = match biome {
        BiomeId::CoralCove => (ox + 110, oy + 14),
        _ => (ox + 56 + boat_dx, oy + 26 + boat_bob),
    };

    let rod_sprite_id = &state.cfg.rod_for_level(state.save.rod_level).sprite_id;
    let rod_sheet = assets.get(rod_sprite_id);
    let rod_frame = rod_state_base + (char_frame % 4);

    if rod_behind {
        fb.blit_sprite(rod_sheet, rod_frame, char_x, char_y, Some(tod));
    }
    let appearance = state.angler_appearance();
    crate::renderer::wardrobe::render_angler_paperdoll(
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
        fb.blit_sprite(rod_sheet, rod_frame, char_x, char_y, Some(tod));
    }

    // Procedural 1px crisp fishing line connecting rod tip to prop_bobber
    let bobber_frame = ((t * 3.0) as usize) % 2;
    let bite_dip = if state.fishing.is_biting() { 2 } else { 0 };
    let (bobber_x, bobber_y) = match biome {
        BiomeId::CozyRiverbank => (ox + 30, oy + 63 + bite_dip),
        // Floats cleanly over the luminous pale white-sand shallows!
        BiomeId::BambooMistGorge => (ox + 32, oy + 66 + bite_dip),
        // Cast directly out from the coastal promontory into the sunlit turquoise canyon!
        BiomeId::CoralCove => (ox + 68, oy + 39 + bite_dip),
        BiomeId::MapleVale | BiomeId::FrostpineValley => (ox + 39, oy + 64 + bite_dip),
    };

    if state.fishing.bobber_visible() {
        if let Some((tx, ty)) = rod_tip_local {
            let line_col = if tod == TimeOfDay::Night {
                palette::CREAM_PAPER
            } else {
                palette::DEEP_SLATE
            };
            fb.draw_line(
                char_x + tx,
                char_y + ty,
                bobber_x + 4,
                bobber_y + 1 + bobber_frame as i32,
                line_col,
            );
        }
        // Subtle submerged translucent fishing line dangling into the crystal-clear Coral Cove canyon
        if biome == BiomeId::CoralCove {
            for sy in (bobber_y + 7)..(bobber_y + 17) {
                fb.blend_opaque_pixel(bobber_x + 4, sy, [0xCB, 0xE3, 0xE6], 0.28);
            }
            for dx in [-4, -3, 3, 4] {
                fb.blend_opaque_pixel(bobber_x + 4 + dx, bobber_y + 6, [0xCB, 0xE3, 0xE6], 0.55);
            }
        }
    }

    if state.fishing.bobber_visible() {
        if state.fishing.is_biting() {
            let rtick = ((t * 8.0) as i32) % 3;
            let rad = 5 + rtick * 2;
            let rcol = if rtick == 0 {
                palette::HONEY_GLOW
            } else {
                palette::WATER_FOAM
            };
            fb.fill_rect(bobber_x + 4 - rad, bobber_y + 5, 2, 1, rcol);
            fb.fill_rect(bobber_x + 3 + rad, bobber_y + 5, 2, 1, rcol);
            fb.put_pixel(bobber_x + 4 - rad + 1, bobber_y + 6, palette::WATER_FOAM);
            fb.put_pixel(bobber_x + 3 + rad, bobber_y + 6, palette::WATER_FOAM);
        }
        draw_equipped_bobber(
            fb,
            assets,
            &state.save.equipped_bobber,
            bobber_frame,
            bobber_x,
            bobber_y,
            tod,
        );
    }
    if let Some(sf) = state.fishing.splash_frame() {
        fb.blit_sprite(
            assets.get("vfx_splash"),
            sf,
            bobber_x - 4,
            bobber_y - 6,
            Some(tod),
        );
    }

    // Feature 27: Cozy Room Multiplayer — Render up to 3 Guests + local speech/emote bubbles!
    crate::renderer::multiplayer::render_room_guests(
        fb,
        assets,
        state,
        biome,
        ox,
        oy,
        oy,
        oy + 90,
        tod,
    );
    crate::renderer::multiplayer::render_local_chat_and_emote(
        fb,
        state,
        char_x,
        char_y,
        ox,
        oy,
        oy + 90,
    );

    // -------------------------------------------------------------------------
    // Layer 7 — Foreground Organic Shoreline Framing (Per-Biome Composition!)
    // Riverbank: Left bush/rock + Cedar wooden pier + Pier lantern
    // Bamboo Gorge: Overhanging left shoulder foliage, mossy boulders & Stone Toro
    // Coral Cove: Seaside cliffside Dock Decor + Tidepool Si Kodock + Beach Lantern!
    // -------------------------------------------------------------------------
    match biome {
        BiomeId::CozyRiverbank => {
            let left_bush_f = ((t * 1.5 * wind) as usize) % bush_sheet.frames.max(1);
            fb.blit_sprite(bush_sheet, left_bush_f, ox + 1, oy + 55, Some(tod));
            fb.blit_sprite(
                assets.get("scenery_rock_mossy"),
                0,
                ox + 2,
                oy + 70,
                Some(tod),
            );

            // Wooden cedar pier at (114, 38)
            fb.blit_sprite(assets.get(biome_def.dock_sprite), 0, ox + 114, oy + 38, Some(tod));

            // Equipped Cozy Dock Decor resting flush on pier planks
            draw_equipped_dock_decor(
                fb,
                assets,
                &state.save.equipped_decor,
                ox + 131,
                oy + 43,
                t,
                wind,
                tod,
            );
        }
        BiomeId::BambooMistGorge => {
            let grass_sheet = assets.get("scenery_grass_undergrowth");
            let fern_sheet = assets.get("scenery_fern_clump");
            let grass_f0 = ((t * 1.5 * wind) as usize) % grass_sheet.frames.max(1);
            let fern_f0 = ((t * 1.45 * wind) as usize) % fern_sheet.frames.max(1);
            let fern_f1 = (((t * 1.35 * wind) as usize) + 1) % fern_sheet.frames.max(1);

            // Organic overhanging far-left foliage + stepped mossy river boulders (NO vertical box wall!)
            fb.blit_sprite(bush_sheet, bush_b_f, ox + 1, oy + 55, Some(tod));
            fb.blit_sprite(fern_sheet, fern_f0, ox + 14, oy + 62, Some(tod));
            fb.blit_sprite(
                assets.get("scenery_rock_bank_left"),
                0,
                ox + 1,
                oy + 69,
                Some(tod),
            );

            // Front-right organically rounded mossy boulder headland (NO DOCK!)
            fb.blit_sprite(assets.get(biome_def.dock_sprite), 0, ox + 109, oy + 49, Some(tod));

            // Lush rimbun foreground ferns & grass hugging the front-right mossy boulders
            fb.blit_sprite(fern_sheet, fern_f0, ox + 117, oy + 73, Some(tod));
            fb.blit_sprite_flipped(fern_sheet, fern_f1, ox + 159, oy + 63, Some(tod), true);
            fb.blit_sprite(grass_sheet, grass_f0, ox + 145, oy + 77, Some(tod));

            // Equipped Dock Decor resting naturally on the FLAT MOSSY BOULDER plateau!
            draw_equipped_dock_decor(
                fb,
                assets,
                &state.save.equipped_decor,
                ox + 130,
                oy + 58,
                t,
                wind,
                tod,
            );
        }
        BiomeId::CoralCove => {
            // Equipped Cozy Dock Decor resting naturally on the sunlit sandy cliff beside the angler!
            draw_equipped_dock_decor(
                fb,
                assets,
                &state.save.equipped_decor,
                ox + 137,
                oy + 28,
                t,
                wind,
                tod,
            );
        }
        BiomeId::MapleVale | BiomeId::FrostpineValley => {}
    }

    // Layer 7b — Clickable Mascot Frog "Si Kodock" perched on left boulder or right pier/rock!
    if let Some(frog) = state.wildlife.frog {
        let (raw_fx, raw_fy, f_frame, flip_x) = frog.render_pose();
        let (fx, fy) = match biome {
            BiomeId::CozyRiverbank => (raw_fx, raw_fy),
            BiomeId::BambooMistGorge => {
                // Ground Si Kodock snugly onto the stepped mossy left boulder or right plateau!
                if raw_fx < 60 {
                    (raw_fx + 1, raw_fy + 2)
                } else {
                    (raw_fx - 6, raw_fy + 16)
                }
            }
            BiomeId::CoralCove => {
                // Perch Si Kodock happily on the sunlit left tidepool rock (or sandy right cliff!)
                if raw_fx < 60 {
                    (7, 29 + (raw_fy - 60).clamp(-4, 2))
                } else {
                    (145, 25 + (raw_fy - 42).clamp(-4, 2))
                }
            }
            BiomeId::MapleVale | BiomeId::FrostpineValley => (raw_fx, raw_fy),
        };
        fb.blit_sprite_flipped(
            assets.get("fx_frog"),
            f_frame,
            ox + fx,
            oy + fy,
            Some(tod),
            flip_x,
        );
        if frog.is_clickable() {
            if ((t * 4.0) as usize) % 2 == 0 {
                fb.put_pixel(ox + fx + 7, oy + fy - 1, palette::HONEY_GLOW);
                fb.put_pixel(ox + fx + 8, oy + fy - 2, palette::CREAM_PAPER);
            }
            hits.push(HitRect::new(
                ox + fx - 2,
                oy + fy - 2,
                20,
                20,
                UiAction::ClickFrog,
            ));
        }
    }

    // -------------------------------------------------------------------------
    // Layer 8 — Biome Lantern & Atmospheric Night Lighting
    // -------------------------------------------------------------------------
    match biome {
        BiomeId::CozyRiverbank => {
            let lantern_sheet = assets.get("prop_lantern");
            if tod == TimeOfDay::Night {
                let lf = 1 + (((t * 4.0) as usize) % 2);
                fb.blit_sprite(lantern_sheet, lf, ox + 152, oy + 28, None);
            } else {
                fb.blit_sprite(lantern_sheet, 0, ox + 152, oy + 28, Some(tod));
            }
            // CPU "Shader-Style" Soft Warm Radial Glow + Dancing Water Reflection around Dock Lantern
            if matches!(tod, TimeOfDay::Evening | TimeOfDay::Night) {
                let flicker = (0.92 + 0.08 * (t * 4.2).sin()) as f32;
                let strength = if tod == TimeOfDay::Night { 0.44 } else { 0.22 };
                let lcx = ox + 159;
                let lcy = oy + 36;
                for dy in -25i32..=25 {
                    for dx in -25i32..=25 {
                        let dist = ((dx * dx + dy * dy) as f32).sqrt();
                        if dist > 2.2 && dist < 25.0 {
                            let falloff = (1.0 - dist / 25.0).powf(1.65) * strength * flicker;
                            fb.blend_opaque_pixel(lcx + dx, lcy + dy, [0xF0, 0xB9, 0x54], falloff);
                        }
                    }
                }
                let shimmer = ((t * 1.9).sin() * 1.2).round() as i32;
                for (ry, x0, x1, a) in [
                    (63, 140, 152, 0.42f32),
                    (66, 142, 154, 0.34),
                    (70, 144, 153, 0.24),
                    (74, 145, 152, 0.16),
                ] {
                    let s = if ry % 2 == 0 { shimmer } else { -shimmer };
                    for xx in (x0 + s)..=(x1 + s) {
                        fb.blend_opaque_pixel(
                            ox + xx,
                            oy + ry,
                            [0xF0, 0xB9, 0x54],
                            a * strength * 2.1,
                        );
                    }
                }
            }
        }
        BiomeId::BambooMistGorge => {
            let toro_sheet = assets.get("prop_stone_toro");
            if tod == TimeOfDay::Night {
                let lf = 1 + (((t * 3.0) as usize) % 2);
                fb.blit_sprite(toro_sheet, lf, ox + 150, oy + 49, None);
            } else {
                fb.blit_sprite(toro_sheet, 0, ox + 150, oy + 49, Some(tod));
            }
            // Serene Night-only Stone Toro radial lantern glow & golden water glint (zero god-rays!)
            render_bamboo_gorge_lighting(fb, ox, oy, tod, t);
        }
        BiomeId::CoralCove => {
            let beach_lantern = assets.get("prop_beach_lantern");
            if tod == TimeOfDay::Night {
                let lf = 1 + (((t * 3.2) as usize) % 2);
                fb.blit_sprite(beach_lantern, lf, ox + 157, oy + 20, None);
            } else {
                fb.blit_sprite(beach_lantern, 0, ox + 157, oy + 20, Some(tod));
            }
            // Cozy Night Seaside Lantern radial glow + gentle underwater reef bioluminescence!
            crate::renderer::coral_cove::render_coral_cove_lighting(fb, ox, oy, tod, t);
        }
        BiomeId::MapleVale | BiomeId::FrostpineValley => {}
    }

    // Mist Plane 4 — Silky low-lying foreground mist ribbons gliding smoothly across
    // the shoreline & water surface (for Coral Cove, strictly clamped ABOVE waterline y<=43!)
    if is_misty {
        if biome == BiomeId::CoralCove {
            fb.blit_mist_translucent_clamped(
                mist_wisp,
                mist_f0,
                ox + 2 + mist_d4,
                oy + 31,
                0.48,
                tod,
                false,
                false,
                ox,
                oy,
                43,
            );
            fb.blit_mist_translucent_clamped(
                mist_wisp,
                mist_f1,
                ox + 108 - mist_d4,
                oy + 27,
                0.44,
                tod,
                true,
                false,
                ox,
                oy,
                43,
            );
            fb.blit_mist_translucent_clamped(
                mist_wisp,
                mist_f0,
                ox + 136 + mist_d4 / 2,
                oy + 31,
                0.42,
                tod,
                false,
                false,
                ox,
                oy,
                43,
            );
        } else {
            fb.blit_mist_translucent(
                mist_wisp,
                mist_f0,
                ox + 2 + mist_d4,
                oy + 65,
                0.52,
                tod,
                false,
                false,
                ox,
                oy,
            );
            fb.blit_mist_translucent(
                mist_wisp,
                mist_f1,
                ox + 48 - mist_d4,
                oy + 72,
                0.45,
                tod,
                true,
                false,
                ox,
                oy,
            );
            fb.blit_mist_translucent(
                mist_low,
                mist_f0,
                ox + 88 + mist_d4,
                oy + 69,
                0.48,
                tod,
                false,
                false,
                ox,
                oy,
            );
            fb.blit_mist_translucent(
                mist_wisp,
                mist_f1,
                ox + 134 - mist_d4,
                oy + 73,
                0.46,
                tod,
                true,
                false,
                ox,
                oy,
            );
        }
    }

    // Cozy Sailing Mist Wipe when switching biomes (0.55s, strictly hard binary alpha!)
    if state.biome_transition_timer > 0.0 {
        let p = (state.biome_transition_timer / 0.55).clamp(0.0, 1.0);
        let sweep = ((1.0 - p) * 180.0).round() as i32;
        let density = (p * 1.15).clamp(0.15, 0.95) as f32;
        fb.blit_mist_translucent(
            mist_tall,
            mist_f0,
            ox - 20 + sweep,
            oy + 24,
            density,
            tod,
            false,
            true,
            ox,
            oy,
        );
        fb.blit_mist_translucent(
            mist_low,
            mist_f1,
            ox + 120 - sweep,
            oy + 52,
            density,
            tod,
            true,
            false,
            ox,
            oy,
        );
    }

    // -------------------------------------------------------------------------
    // Layer 9 — Reaction, Interactive Fishing Hitboxes, Celebration VFX & Fireflies
    // -------------------------------------------------------------------------
    if frenzy {
        let pulse_col = if ((t * 4.0) as usize) % 2 == 0 {
            palette::HONEY_GLOW
        } else {
            palette::AMBER_GOLD
        };
        font::draw_text_outlined(fb, ox + 5, oy + 4, "FRENZY!", pulse_col, palette::INK_PLUM);
    }

    if state.fishing.is_biting() {
        let af = ((t * 6.0) as usize) % 2;
        let alert_x = char_x + 12;
        let alert_y = (char_y - 14).max(oy + 2);
        fb.blit_sprite(assets.get("vfx_alert"), af, alert_x, alert_y, None);
        // Optional Quick-Hook hitboxes (clicking !, angler, or bobber during bite window)
        hits.push(HitRect::new(bobber_x - 8, bobber_y - 9, 24, 22, UiAction::QuickHook));
        hits.push(HitRect::new(char_x, (char_y - 16).max(oy), 28, 44, UiAction::QuickHook));
    } else if state.fishing.phase == FishingPhase::BreakCoffee && !state.meeting_stealth_active {
        // Optional cozy manual cast by clicking the calm casting water zone while resting
        if biome == BiomeId::CoralCove {
            hits.push(HitRect::new(ox + 26, oy + 42, 74, 36, UiAction::ManualCast));
        } else {
            hits.push(HitRect::new(ox + 20, oy + 54, 34, 26, UiAction::ManualCast));
        }
    }

    if let FishingPhase::Caught {
        sprite_id,
        rarity,
        used_star_bait,
        grade,
        perfect_hook,
        is_new_species,
        is_new_record,
        ..
    } = &state.fishing.phase
    {
        let float_dy = -((state.fishing.phase_elapsed * 4.0).min(4.0) as i32);
        let catch_x = char_x + 8;
        let catch_y = (char_y - 18).max(oy + 4) + float_dy;
        fb.blit_sprite(assets.get(sprite_id), 0, catch_x, catch_y, None);

        let high_tier = *perfect_hook
            || *grade >= 3
            || *used_star_bait
            || rarity == "Uncommon"
            || rarity == "Rare"
            || rarity == "Mythic"
            || rarity == "Bonus";
        if high_tier {
            let spf = ((t * 8.0) as usize) % 4;
            fb.blit_sprite(
                assets.get("vfx_sparkle"),
                spf,
                catch_x + 2,
                (catch_y - 6).max(oy + 1),
                None,
            );
            if *perfect_hook || *grade >= 3 || rarity == "Mythic" {
                let spf2 = (spf + 2) % 4;
                fb.blit_sprite(
                    assets.get("vfx_sparkle"),
                    spf2,
                    catch_x - 9,
                    catch_y + 2,
                    None,
                );
            }
        }

        // Crisp celebration micro-badge (HOOK! / NEW! / REC!) + Trophy star pips
        // Placed to the left of the caught sprite in Coral Cove so it stays well inside the frame
        let badge_x = if biome == BiomeId::CoralCove {
            (catch_x - 34).max(ox + 4)
        } else {
            catch_x + 18
        };
        let badge = if *perfect_hook {
            Some(("HOOK!", palette::HONEY_GLOW))
        } else if *is_new_species {
            Some(("NEW!", palette::AMBER_GOLD))
        } else if *is_new_record {
            Some(("REC!", palette::SPROUT_TIP))
        } else {
            None
        };
        if let Some((lbl, col)) = badge {
            font::draw_text_outlined(fb, badge_x, (catch_y - 2).max(oy + 2), lbl, col, palette::INK_PLUM);
        }
        if *grade >= 1 && rarity != "Bonus" {
            let stars = match *grade {
                3 => "***",
                2 => "**",
                _ => "*",
            };
            let star_col = match *grade {
                3 => palette::HONEY_GLOW,
                2 => palette::AMBER_GOLD,
                _ => palette::CREAM_PAPER,
            };
            let sy = if badge.is_some() {
                (catch_y + 7).max(oy + 10)
            } else {
                (catch_y + 3).max(oy + 6)
            };
            font::draw_text_outlined(fb, badge_x, sy, stars, star_col, palette::INK_PLUM);
        }
    }

    if state.external_sparkle_timer > 0.0 {
        let spf = ((t * 8.0) as usize) % 4;
        fb.blit_sprite(
            assets.get("vfx_sparkle"),
            spf,
            char_x + 10,
            (char_y - 12).max(oy + 2),
            None,
        );
    }

    if tod == TimeOfDay::Night || (weather == WeatherKind::Misty && tod == TimeOfDay::Evening) {
        let ff_sheet = assets.get("fx_firefly");
        let base_pts: &[(i32, i32)] = if tod == TimeOfDay::Night && weather == WeatherKind::Misty {
            &[
                (130, 30),
                (144, 20),
                (108, 38),
                (22, 42),
                (86, 32),
                (44, 36),
            ]
        } else if tod == TimeOfDay::Night {
            &[(130, 30), (144, 20), (108, 38), (22, 42)]
        } else {
            &[(130, 32), (24, 42)]
        };
        for (i, (bx, by)) in base_pts.iter().enumerate() {
            let phase = t * 1.4 + (i as f64) * 2.1;
            let fx = ox + bx + (phase.sin() * 3.0) as i32;
            let fy = oy + by + ((phase * 1.3).cos() * 2.5) as i32;
            let ff_idx = ((t * 3.0) as usize + i) % 2;
            fb.blit_sprite(ff_sheet, ff_idx, fx, fy, None);
        }
    }

    // -------------------------------------------------------------------------
    // Layer 10 — Flat Grounded 4px Bottom Focus Progress Bar (y = 86..89)
    // Spans x = 3..176 (width 174) so it sits cleanly under left & right mossy stones!
    // -------------------------------------------------------------------------
    let bar_x = ox + 3;
    let bar_w = 174;
    let bar_y = oy + 86;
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

    // Compact Cozy Break Session Haul Card in Peek Mode (180x90) — strictly hard binary alpha!
    if allow_peek_toolbar && state.ui_mode == UiMode::Minimized {
        if let Some(haul) = state.active_session_haul() {
            let s = crate::core::i18n::strings(state.locale);
            let cx = ox + 8;
            let cy = oy + 18;
            let cw = 164;
            let ch = 62;

            fb.fill_rect(cx, cy, cw, ch, palette::CREAM_PAPER);
            fb.stroke_rect(cx, cy, cw, ch, palette::INK_PLUM);
            fb.stroke_rect(cx + 1, cy + 1, cw - 2, ch - 2, palette::AMBER_GOLD);

            // Header bar (h=13)
            fb.fill_rect(cx + 2, cy + 2, cw - 4, 13, palette::OAK_WARM);
            fb.fill_rect(cx + 2, cy + 15, cw - 4, 1, palette::INK_PLUM);
            let title = format!("{}m {}", haul.focus_minutes, s.haul_title_suffix);
            font::draw_text_clipped(fb, cx + 6, cy + 5, cw - 24, &title, palette::HONEY_GLOW);

            // Tiny [x] dismiss button
            let xbx = cx + cw - 14;
            let xby = cy + 3;
            fb.fill_rect(xbx, xby, 11, 11, palette::TERRACOTTA);
            fb.stroke_rect(xbx, xby, 11, 11, palette::INK_PLUM);
            font::draw_text(fb, xbx + 3, xby + 2, "x", palette::CREAM_PAPER);
            hits.push(HitRect::new(xbx, xby, 11, 11, UiAction::DismissSessionHaul));

            // Left 18x18 showcase icon (best catch or coffee mug)
            let ix = cx + 5;
            let iy = cy + 19;
            fb.fill_rect(ix, iy, 18, 18, palette::PARCHMENT_MID);
            fb.stroke_rect(ix, iy, 18, 18, palette::CEDAR_BASE);
            let sp_id = haul.best_sprite_id.as_deref().unwrap_or("decor_coffee");
            let sheet = assets.get(sp_id);
            let sx = ix + (18 - sheet.frame_width as i32) / 2;
            let sy = iy + (18 - sheet.frame_height as i32) / 2;
            fb.blit_sprite(sheet, 0, sx, sy, None);

            // Right summary lines
            let line1 = if haul.new_species > 0 {
                format!(
                    "{} {}, {} {}, +{}C",
                    haul.fish_caught,
                    s.haul_fish_lbl,
                    haul.new_species,
                    s.haul_new_short,
                    haul.coins_earned
                )
            } else {
                format!(
                    "{} {}, +{}C",
                    haul.fish_caught, s.haul_fish_lbl, haul.coins_earned
                )
            };
            font::draw_text_clipped(fb, cx + 27, cy + 20, cw - 32, &line1, palette::INK_PLUM);

            let line2 = if let Some(best_name) = &haul.best_fish_name {
                let stars = match haul.best_grade {
                    3 => "***",
                    2 => "**",
                    _ => "*",
                };
                format!("{} {} {}", s.haul_best_lbl, best_name, stars)
            } else {
                s.haul_quiet_msg.to_string()
            };
            font::draw_text_clipped(fb, cx + 27, cy + 31, cw - 32, &line2, palette::BARK_DARK);

            // Bottom break relax line + [NICE!/SIP!] dismiss button
            font::draw_text_clipped(
                fb,
                cx + 6,
                cy + 47,
                cw - 52,
                s.haul_break_short,
                palette::PINE_BASE,
            );
            let okx = cx + cw - 44;
            let oky = cy + 44;
            fb.fill_rect(okx, oky, 39, 13, palette::SAGE_LEAF);
            fb.stroke_rect(okx, oky, 39, 13, palette::INK_PLUM);
            let okw = font::measure_text(s.haul_ok_btn);
            font::draw_text_clipped(
                fb,
                okx + ((39 - okw) / 2).max(2),
                oky + 3,
                35,
                s.haul_ok_btn,
                palette::INK_PLUM,
            );
            hits.push(HitRect::new(okx, oky, 39, 13, UiAction::DismissSessionHaul));
        }
    }

    // Feature 24: Living Cozy Diorama Music Reactivity (wooden mini-radio + floating pixel notes)
    render_diorama_music_vfx(fb, state, ox, oy, MIN_H as i32);

    // Peek Mode micro-toolbar on mouse hover in Minimized 180x90 mode
    if allow_peek_toolbar && state.ui_mode == UiMode::Minimized && state.hovered {
        render_peek_toolbar(fb, assets, state, ox, oy, hits);
    }
}

/// Feature 24: Cozy Wooden Mini-Radio on dock + floating pixel music notes synchronized to BPM.
fn render_diorama_music_vfx(
    fb: &mut Framebuffer,
    state: &GameState,
    ox: i32,
    oy: i32,
    h: i32,
) {
    if !state.is_music_actively_playing() || !state.save.settings.diorama_music_notes {
        return;
    }
    let bpm = state.active_music_bpm().max(60) as f64;
    let beat_phase = state.anim_time * (bpm / 60.0) * std::f64::consts::TAU;
    let pulse_led = beat_phase.sin() > 0.15;

    // Compact wooden retro radio perched cleanly on the right dock edge (11x8 px)
    let rx = ox + 157;
    let ry = oy + h - 38;
    // Tiny copper antenna
    fb.put_pixel(rx + 9, ry - 2, palette::INK_PLUM);
    fb.put_pixel(rx + 8, ry - 1, palette::SAND_HIGHLIGHT);
    // Wooden cabinet
    fb.fill_rect(rx, ry, 11, 8, palette::CEDAR_BASE);
    fb.stroke_rect(rx, ry, 11, 8, palette::INK_PLUM);
    fb.fill_rect(rx + 1, ry + 1, 9, 1, palette::OAK_WARM);
    // Speaker grille (left) + glowing tuning dial LED (right)
    fb.fill_rect(rx + 2, ry + 3, 4, 3, palette::DEEP_SLATE);
    fb.put_pixel(rx + 3, ry + 4, palette::MUTED_STONE);
    fb.fill_rect(
        rx + 7,
        ry + 3,
        2,
        2,
        if pulse_led {
            palette::HONEY_GLOW
        } else {
            palette::AMBER_GOLD
        },
    );

    // 2 gently floating pixel music notes drifting upward from the radio
    for i in 0..2 {
        let cycle = (state.anim_time * 0.55 + (i as f64) * 0.5) % 1.0;
        let ny = ry - 6 - (cycle * 16.0).round() as i32;
        let nx = rx + 2 + ((cycle * std::f64::consts::TAU + (i as f64) * 1.8).sin() * 3.0).round() as i32;
        let note_col = if i == 0 {
            palette::AMBER_GOLD
        } else {
            palette::HONEY_GLOW
        };
        // Crisp 4x5 outlined eighth-note (hard binary alpha 255)
        fb.fill_rect(nx + 1, ny, 3, 2, palette::INK_PLUM);
        fb.fill_rect(nx + 1, ny + 1, 1, 4, palette::INK_PLUM);
        fb.fill_rect(nx, ny + 3, 3, 2, palette::INK_PLUM);
        fb.put_pixel(nx + 2, ny, note_col);
        fb.put_pixel(nx + 3, ny, note_col);
        fb.put_pixel(nx + 2, ny + 1, note_col);
        fb.put_pixel(nx + 2, ny + 2, note_col);
        fb.put_pixel(nx + 1, ny + 3, note_col);
        fb.put_pixel(nx + 2, ny + 3, note_col);
    }
}

/// Unified Feature 24 Peek Mode toolbar across both 180x90 and tall 180x135 dioramas:
/// Left 1-click Quick-Productivity cluster `[Tasks] [Agenda] [Audio]` + Center Clock + Right core controls.
fn render_peek_toolbar(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    ox: i32,
    oy: i32,
    hits: &mut Vec<HitRect>,
) {
    use crate::core::state::QuickPopoverKind;
    use crate::renderer::icons::{self, MiniIcon};

    let ui_icons = assets.get("ui_icons");
    let clock = state.timer.display_clock();
    let s = crate::core::i18n::strings(state.locale);
    let id = matches!(state.locale, crate::core::i18n::Locale::Id);

    // --- LEFT: 1-Click Productivity & Audio Quick-Launch Cluster (x=ox+3..ox+49) ---
    let qt_x = ox + 3;
    let qt_y = oy + 2;
    let qt_act = UiAction::OpenQuickPopover(QuickPopoverKind::Tasks);
    let qt_hov = state.hovered_action == Some(qt_act.clone());
    fb.fill_rect(qt_x, qt_y, 14, 14, palette::CEDAR_BASE);
    fb.stroke_rect(
        qt_x,
        qt_y,
        14,
        14,
        if qt_hov { palette::HONEY_GLOW } else { palette::INK_PLUM },
    );
    icons::draw_mini_icon(fb, MiniIcon::Tasks, qt_x + 3, qt_y + 3, palette::CREAM_PAPER);
    if state.open_tasks_count() > 0 {
        fb.fill_rect(qt_x + 10, qt_y + 1, 3, 3, palette::AMBER_GOLD);
        fb.put_pixel(qt_x + 11, qt_y + 2, palette::HONEY_GLOW);
    }
    hits.push(HitRect::new(qt_x, qt_y, 14, 14, qt_act));

    let qa_x = ox + 19;
    let qa_y = oy + 2;
    let qa_act = UiAction::OpenQuickPopover(QuickPopoverKind::Agenda);
    let qa_hov = state.hovered_action == Some(qa_act.clone());
    fb.fill_rect(qa_x, qa_y, 14, 14, palette::CEDAR_BASE);
    fb.stroke_rect(
        qa_x,
        qa_y,
        14,
        14,
        if qa_hov { palette::HONEY_GLOW } else { palette::INK_PLUM },
    );
    icons::draw_mini_icon(fb, MiniIcon::Calendar, qa_x + 2, qa_y + 2, palette::CREAM_PAPER);
    if !state.sync_ui.events.is_empty() {
        fb.fill_rect(qa_x + 10, qa_y + 1, 3, 3, palette::SAGE_LEAF);
    }
    hits.push(HitRect::new(qa_x, qa_y, 14, 14, qa_act));

    let qm_x = ox + 35;
    let qm_y = oy + 2;
    let qm_act = UiAction::OpenQuickPopover(QuickPopoverKind::Audio);
    let qm_hov = state.hovered_action == Some(qm_act.clone());
    let qm_bg = if state.is_music_actively_playing() {
        palette::AMBER_GOLD
    } else if state.save.settings.sound_enabled && !state.meeting_stealth_active {
        palette::SAGE_LEAF
    } else {
        palette::CEDAR_BASE
    };
    let qm_fg = if qm_bg == palette::CEDAR_BASE {
        palette::CREAM_PAPER
    } else {
        palette::INK_PLUM
    };
    fb.fill_rect(qm_x, qm_y, 14, 14, qm_bg);
    fb.stroke_rect(
        qm_x,
        qm_y,
        14,
        14,
        if qm_hov { palette::HONEY_GLOW } else { palette::INK_PLUM },
    );
    icons::draw_mini_icon(fb, MiniIcon::MusicNote, qm_x + 3, qm_y + 3, qm_fg);
    hits.push(HitRect::new(qm_x, qm_y, 14, 14, qm_act));

    // --- CENTER: Timer Readout cleanly centered between left & right clusters ---
    let clock_w = font::measure_text(&clock);
    let clock_x = ox + 52 + ((60 - clock_w) / 2).max(0);
    font::draw_text_outlined(
        fb,
        clock_x,
        oy + 5,
        &clock,
        palette::CREAM_PAPER,
        palette::INK_PLUM,
    );

    // --- RIGHT: Core 4 Controls (Mute / Pin / Play-Pause / Full Expand) ---
    let aud_x = ox + 114;
    let aud_y = oy + 2;
    let aud_on = state.save.settings.sound_enabled && !state.meeting_stealth_active;
    let aud_hov = state.hovered_action == Some(UiAction::ToggleSound);
    let aud_bg = if aud_on {
        palette::SAGE_LEAF
    } else {
        palette::CEDAR_BASE
    };
    fb.fill_rect(aud_x, aud_y, 14, 14, aud_bg);
    fb.stroke_rect(
        aud_x,
        aud_y,
        14,
        14,
        if aud_hov { palette::HONEY_GLOW } else { palette::INK_PLUM },
    );
    fb.blit_sprite(ui_icons, if aud_on { 11 } else { 12 }, aud_x + 1, aud_y + 1, None);
    hits.push(HitRect::new(aud_x, aud_y, 14, 14, UiAction::ToggleSound));

    let pin_x = ox + 130;
    let pin_y = oy + 2;
    let pinned = !state.save.settings.notch_auto_hide || !state.save.settings.dock_edge.is_docked();
    let pin_hov = state.hovered_action == Some(UiAction::ToggleNotchAutoHide);
    let pin_bg = if pinned {
        palette::SAGE_LEAF
    } else {
        palette::CEDAR_BASE
    };
    fb.fill_rect(pin_x, pin_y, 14, 14, pin_bg);
    fb.stroke_rect(
        pin_x,
        pin_y,
        14,
        14,
        if pin_hov { palette::HONEY_GLOW } else { palette::INK_PLUM },
    );
    fb.blit_sprite(ui_icons, if pinned { 9 } else { 8 }, pin_x + 1, pin_y + 1, None);
    hits.push(HitRect::new(pin_x, pin_y, 14, 14, UiAction::ToggleNotchAutoHide));

    let pp_x = ox + 146;
    let pp_y = oy + 2;
    let pp_hov = state.hovered_action == Some(UiAction::ToggleFocus);
    fb.fill_rect(pp_x, pp_y, 14, 14, palette::CEDAR_BASE);
    fb.stroke_rect(
        pp_x,
        pp_y,
        14,
        14,
        if pp_hov { palette::HONEY_GLOW } else { palette::INK_PLUM },
    );
    fb.blit_sprite(
        ui_icons,
        if state.timer.running { 1 } else { 0 },
        pp_x + 1,
        pp_y + 1,
        None,
    );
    hits.push(HitRect::new(pp_x, pp_y, 14, 14, UiAction::ToggleFocus));

    let ex_x = ox + 162;
    let ex_y = oy + 2;
    let ex_hov = state.hovered_action == Some(UiAction::ToggleExpand);
    fb.fill_rect(ex_x, ex_y, 14, 14, palette::CEDAR_BASE);
    fb.stroke_rect(
        ex_x,
        ex_y,
        14,
        14,
        if ex_hov { palette::HONEY_GLOW } else { palette::INK_PLUM },
    );
    fb.blit_sprite(ui_icons, 2, ex_x + 1, ex_y + 1, None);
    hits.push(HitRect::new(ex_x, ex_y, 14, 14, UiAction::ToggleExpand));

    // 150ms bilingual hover tooltip bubble for all 7 Peek toolbar buttons
    if state.hovered_action_timer >= 0.15 {
        let tip_info: Option<(&str, i32)> = match state.hovered_action {
            Some(UiAction::OpenQuickPopover(QuickPopoverKind::Tasks)) => Some((
                if id { "Tugas Cepat (Alt+Shift+T)" } else { "Quick Tasks (Alt+Shift+T)" },
                qt_x + 7,
            )),
            Some(UiAction::OpenQuickPopover(QuickPopoverKind::Agenda)) => Some((
                if id { "Agenda & Almanak (Alt+Shift+C)" } else { "Agenda & Almanac (Alt+Shift+C)" },
                qa_x + 7,
            )),
            Some(UiAction::OpenQuickPopover(QuickPopoverKind::Audio)) => Some((
                if id { "Studio Lo-Fi & Mixer (Alt+Shift+L)" } else { "Lo-Fi Audio Studio (Alt+Shift+L)" },
                qm_x + 7,
            )),
            Some(UiAction::ToggleSound) => Some((
                if state.save.settings.sound_enabled {
                    s.tip_audio_mute
                } else {
                    s.tip_audio_unmute
                },
                aud_x + 7,
            )),
            Some(UiAction::ToggleNotchAutoHide) => {
                Some((if pinned { s.tip_unpin } else { s.tip_pin }, pin_x + 7))
            }
            Some(UiAction::ToggleFocus) => Some((
                if state.timer.running {
                    s.tip_focus_pause
                } else {
                    s.tip_focus_start
                },
                pp_x + 7,
            )),
            Some(UiAction::ToggleExpand) => Some((s.tip_expand, ex_x + 7)),
            _ => None,
        };
        if let Some((label, anchor_cx)) = tip_info {
            let tw = font::measure_text(label);
            let bw = (tw + 8).min(MIN_W as i32 - 4);
            let bh = 13;
            let min_bx = (ox + 2).max(1);
            let max_bx = (ox + MIN_W as i32 - bw - 2)
                .min(fb.width as i32 - bw - 1)
                .max(min_bx);
            let bx = (anchor_cx - bw / 2).clamp(min_bx, max_bx);
            let by = oy + 19;

            let caret_x = anchor_cx.clamp(bx + 3, bx + bw - 4);
            fb.put_pixel(caret_x, by - 2, palette::INK_PLUM);
            fb.put_pixel(caret_x - 1, by - 1, palette::INK_PLUM);
            fb.put_pixel(caret_x, by - 1, palette::DEEP_SLATE);
            fb.put_pixel(caret_x + 1, by - 1, palette::INK_PLUM);

            fb.fill_rect(bx, by, bw, bh, palette::DEEP_SLATE);
            fb.stroke_rect(bx, by, bw, bh, palette::INK_PLUM);
            fb.fill_rect(bx + 1, by + 1, (bw - 2).max(0), 1, palette::OAK_WARM);
            fb.put_pixel(caret_x, by, palette::DEEP_SLATE);
            font::draw_text_clipped(fb, bx + 4, by + 3, bw - 8, label, palette::CREAM_PAPER);
        }
    }
}

/// Shared diorama overlays reused by custom biome renderers (e.g., Maple Vale tall `180x135`):
/// Sailing Mist Wipe, `FRENZY!` badge, Quick-Hook `!`, Manual Break Cast, Catch Celebration,
/// External Sparkle, Break Session Haul Card, and Peek Micro-Toolbar + 150ms hover tooltips.
#[allow(clippy::too_many_arguments)]
pub fn render_diorama_overlays(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    ox: i32,
    oy: i32,
    view_h: i32,
    char_x: i32,
    char_y: i32,
    bobber_x: i32,
    bobber_y: i32,
    hits: &mut Vec<HitRect>,
    allow_peek_toolbar: bool,
) {
    let tod = state.current_time_of_day();
    let frenzy = state.is_frenzy_active();
    let t = state.anim_time;

    // Sailing Mist Wipe when switching biomes
    if state.biome_transition_timer > 0.0 {
        let mist_tall = assets.get("fx_mist_bank_tall");
        let mist_low = assets.get("fx_mist_bank_low");
        let mist_f0 = ((t * 0.7) as usize) % mist_tall.frames.max(1);
        let mist_f1 = (((t * 0.6) as usize) + 1) % mist_low.frames.max(1);
        let p = (state.biome_transition_timer / 0.55).clamp(0.0, 1.0);
        let sweep = ((1.0 - p) * 180.0).round() as i32;
        let density = (p * 1.15).clamp(0.15, 0.95) as f32;
        fb.blit_mist_translucent(
            mist_tall,
            mist_f0,
            ox - 20 + sweep,
            oy + view_h / 3,
            density,
            tod,
            false,
            true,
            ox,
            oy,
        );
        fb.blit_mist_translucent(
            mist_low,
            mist_f1,
            ox + 120 - sweep,
            oy + (view_h * 2) / 3,
            density,
            tod,
            true,
            false,
            ox,
            oy,
        );
    }

    if frenzy {
        let pulse_col = if ((t * 4.0) as usize) % 2 == 0 {
            palette::HONEY_GLOW
        } else {
            palette::AMBER_GOLD
        };
        font::draw_text_outlined(fb, ox + 5, oy + 4, "FRENZY!", pulse_col, palette::INK_PLUM);
    }

    if state.fishing.is_biting() {
        let af = ((t * 6.0) as usize) % 2;
        let alert_x = char_x + 12;
        let alert_y = (char_y - 14).max(oy + 2);
        fb.blit_sprite(assets.get("vfx_alert"), af, alert_x, alert_y, None);
        hits.push(HitRect::new(bobber_x - 8, bobber_y - 9, 24, 22, UiAction::QuickHook));
        hits.push(HitRect::new(char_x, (char_y - 16).max(oy), 28, 44, UiAction::QuickHook));
    } else if state.fishing.phase == FishingPhase::BreakCoffee && !state.meeting_stealth_active {
        hits.push(HitRect::new(ox + 22, oy + view_h - 36, 40, 28, UiAction::ManualCast));
    }

    if let FishingPhase::Caught {
        sprite_id,
        rarity,
        used_star_bait,
        grade,
        perfect_hook,
        is_new_species,
        is_new_record,
        ..
    } = &state.fishing.phase
    {
        let float_dy = -((state.fishing.phase_elapsed * 4.0).min(4.0) as i32);
        let catch_x = char_x + 8;
        let catch_y = (char_y - 18).max(oy + 4) + float_dy;
        fb.blit_sprite(assets.get(sprite_id), 0, catch_x, catch_y, None);

        let high_tier = *perfect_hook
            || *grade >= 3
            || *used_star_bait
            || rarity == "Uncommon"
            || rarity == "Rare"
            || rarity == "Mythic"
            || rarity == "Bonus";
        if high_tier {
            let spf = ((t * 8.0) as usize) % 4;
            fb.blit_sprite(assets.get("vfx_sparkle"), spf, catch_x + 2, (catch_y - 6).max(oy + 1), None);
        }

        let badge_x = catch_x + 18;
        let badge = if *perfect_hook {
            Some(("HOOK!", palette::HONEY_GLOW))
        } else if *is_new_species {
            Some(("NEW!", palette::AMBER_GOLD))
        } else if *is_new_record {
            Some(("REC!", palette::SPROUT_TIP))
        } else {
            None
        };
        if let Some((lbl, col)) = badge {
            font::draw_text_outlined(fb, badge_x, (catch_y - 2).max(oy + 2), lbl, col, palette::INK_PLUM);
        }
        if *grade >= 1 && rarity != "Bonus" {
            let stars = match *grade {
                3 => "***",
                2 => "**",
                _ => "*",
            };
            let star_col = match *grade {
                3 => palette::HONEY_GLOW,
                2 => palette::AMBER_GOLD,
                _ => palette::CREAM_PAPER,
            };
            let sy = if badge.is_some() {
                (catch_y + 7).max(oy + 10)
            } else {
                (catch_y + 3).max(oy + 6)
            };
            font::draw_text_outlined(fb, badge_x, sy, stars, star_col, palette::INK_PLUM);
        }
    }

    if state.external_sparkle_timer > 0.0 {
        let spf = ((t * 8.0) as usize) % 4;
        fb.blit_sprite(assets.get("vfx_sparkle"), spf, char_x + 10, (char_y - 12).max(oy + 2), None);
    }

    // Compact Cozy Break Session Haul Card in Peek Mode
    if allow_peek_toolbar && state.ui_mode == UiMode::Minimized {
        if let Some(haul) = state.active_session_haul() {
            let s = crate::core::i18n::strings(state.locale);
            let cx = ox + 8;
            let cy = oy + ((view_h - 62) / 2).max(18);
            let cw = 164;
            let ch = 62;
            fb.fill_rect(cx, cy, cw, ch, palette::CREAM_PAPER);
            fb.stroke_rect(cx, cy, cw, ch, palette::INK_PLUM);
            fb.stroke_rect(cx + 1, cy + 1, cw - 2, ch - 2, palette::AMBER_GOLD);
            fb.fill_rect(cx + 2, cy + 2, cw - 4, 13, palette::OAK_WARM);
            fb.fill_rect(cx + 2, cy + 15, cw - 4, 1, palette::INK_PLUM);
            let title = format!("{}m {}", haul.focus_minutes, s.haul_title_suffix);
            font::draw_text_clipped(fb, cx + 6, cy + 5, cw - 24, &title, palette::HONEY_GLOW);
            let xbx = cx + cw - 14;
            let xby = cy + 3;
            fb.fill_rect(xbx, xby, 11, 11, palette::TERRACOTTA);
            fb.stroke_rect(xbx, xby, 11, 11, palette::INK_PLUM);
            font::draw_text(fb, xbx + 3, xby + 2, "x", palette::CREAM_PAPER);
            hits.push(HitRect::new(xbx, xby, 11, 11, UiAction::DismissSessionHaul));

            let ix = cx + 5;
            let iy = cy + 19;
            fb.fill_rect(ix, iy, 18, 18, palette::PARCHMENT_MID);
            fb.stroke_rect(ix, iy, 18, 18, palette::CEDAR_BASE);
            let sp_id = haul.best_sprite_id.as_deref().unwrap_or("decor_coffee");
            let sheet = assets.get(sp_id);
            fb.blit_sprite(
                sheet,
                0,
                ix + (18 - sheet.frame_width as i32) / 2,
                iy + (18 - sheet.frame_height as i32) / 2,
                None,
            );
            let line1 = if haul.new_species > 0 {
                format!(
                    "{} {}, {} {}, +{}C",
                    haul.fish_caught, s.haul_fish_lbl, haul.new_species, s.haul_new_short, haul.coins_earned
                )
            } else {
                format!("{} {}, +{}C", haul.fish_caught, s.haul_fish_lbl, haul.coins_earned)
            };
            font::draw_text_clipped(fb, cx + 27, cy + 20, cw - 32, &line1, palette::INK_PLUM);
            let line2 = if let Some(best_name) = &haul.best_fish_name {
                let stars = match haul.best_grade {
                    3 => "***",
                    2 => "**",
                    _ => "*",
                };
                format!("{} {} {}", s.haul_best_lbl, best_name, stars)
            } else {
                s.haul_quiet_msg.to_string()
            };
            font::draw_text_clipped(fb, cx + 27, cy + 31, cw - 32, &line2, palette::BARK_DARK);
            font::draw_text_clipped(fb, cx + 6, cy + 47, cw - 52, s.haul_break_short, palette::PINE_BASE);
            let okx = cx + cw - 44;
            let oky = cy + 44;
            fb.fill_rect(okx, oky, 39, 13, palette::SAGE_LEAF);
            fb.stroke_rect(okx, oky, 39, 13, palette::INK_PLUM);
            let okw = font::measure_text(s.haul_ok_btn);
            font::draw_text_clipped(fb, okx + ((39 - okw) / 2).max(2), oky + 3, 35, s.haul_ok_btn, palette::INK_PLUM);
            hits.push(HitRect::new(okx, oky, 39, 13, UiAction::DismissSessionHaul));
        }
    }

    // Feature 24: Living Cozy Diorama Music Reactivity (wooden mini-radio + floating pixel notes)
    render_diorama_music_vfx(fb, state, ox, oy, 135);

    // Peek Mode micro-toolbar on mouse hover
    if allow_peek_toolbar && state.ui_mode == UiMode::Minimized && state.hovered {
        render_peek_toolbar(fb, assets, state, ox, oy, hits);
    }
}

/// Subtle animated celestial shimmer trailing down the upper S-curve river gorge
/// for Morning (sunrise), Evening (sunset), and Night (moonbeam), feeding smoothly
/// into the mirror-reflection river water below.
fn render_river_bend_shimmer(
    fb: &mut Framebuffer,
    ox: i32,
    oy: i32,
    tod: TimeOfDay,
    t: f64,
) {
    if tod == TimeOfDay::Day {
        return;
    }
    let tick = (t * 2.0) as i32;
    let (primary, secondary) = match tod {
        TimeOfDay::Morning => (palette::HONEY_GLOW, palette::AMBER_GOLD),
        TimeOfDay::Evening => (palette::AMBER_GOLD, palette::CORAL_FISH),
        TimeOfDay::Night => (palette::CREAM_PAPER, palette::WATER_FOAM),
        TimeOfDay::Day => unreachable!(),
    };

    // Upper gorge reflection streaks (y=47..53) joining sunrise/sunset/moon into mirror corridor
    let bands: [(i32, i32, i32, i32); 4] = [
        (47, 49, 5, 0),
        (49, 49, 6, 1),
        (51, 50, 7, 2),
        (53, 50, 8, 3),
    ];

    for (idx, (ry, cx, base_len, phase)) in bands.iter().enumerate() {
        let wobble = ((tick + phase) % 4) - 1;
        let len = (base_len + if (tick + idx as i32) % 2 == 0 { 1 } else { -1 }).max(2);
        let x0 = cx - (len / 2) + wobble;
        let col = if idx < 2 || (tod == TimeOfDay::Evening && idx == 2) {
            primary
        } else {
            secondary
        };
        fb.fill_rect(ox + x0, oy + ry, len, 1, col);
        if tod == TimeOfDay::Evening && idx < 3 {
            fb.put_pixel(ox + cx + wobble, oy + ry, palette::HONEY_GLOW);
        }
    }

    // Nighttime warm golden dock-lantern reflection shimmering gently in the dark water bay under the dock!
    if tod == TimeOfDay::Night {
        let w1 = if (tick % 2) == 0 { 0 } else { 1 };
        let w2 = if ((tick + 1) % 4) < 2 { 0 } else { -1 };
        let lantern_rows: [(i32, i32, i32, [u8; 4]); 6] = [
            (70, 150 + w1, 6, palette::AMBER_GOLD),
            (72, 151 + w2, 5, palette::HONEY_GLOW),
            (74, 149 + w1, 7, palette::AMBER_GOLD),
            (77, 151 + w2, 5, palette::HONEY_GLOW),
            (80, 150 + w1, 5, palette::AMBER_GOLD),
            (83, 152 + w2, 3, palette::AMBER_GOLD),
        ];
        for (ry, rx, rlen, col) in lantern_rows {
            fb.fill_rect(ox + rx, oy + ry, rlen, 1, col);
        }
    }
}


/// Phase 4C: Renders either the classic 8x8 wooden bobber or a crafted 12x12 custom
/// bobber (`bobber_duck`, `bobber_lotus`, `bobber_lantern`) in both the Main Diorama
/// and Bottom Taskbar Promenade. `bobber_lantern` glows warm full-bright at Evening/Night!
pub fn draw_equipped_bobber(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    equipped_bobber: &str,
    bobber_frame: usize,
    bobber_x: i32,
    bobber_y: i32,
    tod: TimeOfDay,
) {
    match equipped_bobber {
        "bobber_duck" | "bobber_lotus" | "bobber_lily" | "bobber_shell" => {
            let sheet = assets.get(equipped_bobber);
            fb.blit_sprite(
                sheet,
                bobber_frame % sheet.frames.max(1),
                bobber_x - 2,
                bobber_y - 3,
                Some(tod),
            );
        }
        "bobber_lantern" => {
            let sheet = assets.get("bobber_lantern");
            let glowing = matches!(tod, TimeOfDay::Evening | TimeOfDay::Night);
            let tint = if glowing { None } else { Some(tod) };
            fb.blit_sprite(
                sheet,
                bobber_frame % sheet.frames.max(1),
                bobber_x - 2,
                bobber_y - 3,
                tint,
            );
            if glowing {
                // Cozy golden reflection shimmer right beneath the floating lantern
                fb.fill_rect(bobber_x + 1, bobber_y + 9, 6, 1, palette::AMBER_GOLD);
                fb.fill_rect(bobber_x + 2, bobber_y + 10, 4, 1, palette::HONEY_GLOW);
            }
        }
        _ => {
            let sheet = assets.get("prop_bobber");
            fb.blit_sprite(
                sheet,
                bobber_frame % sheet.frames.max(1),
                bobber_x,
                bobber_y,
                Some(tod),
            );
        }
    }
}

/// Phase 4C: Renders the equipped animated 16x16 Dock Decor prop (`decor_coffee`,
/// `decor_bonsai`, `decor_windchime`) on the wooden pier planks in both Main Diorama
/// and Bottom Taskbar Promenade.
#[allow(clippy::too_many_arguments)]
pub fn draw_equipped_dock_decor(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    equipped_decor: &str,
    dx: i32,
    dy: i32,
    t: f64,
    wind: f64,
    tod: TimeOfDay,
) {
    if equipped_decor.is_empty() || equipped_decor == "none" {
        return;
    }
    let sheet = assets.get(equipped_decor);
    let speed = match equipped_decor {
        "decor_coffee" => 1.8,
        "decor_windchime" => 2.2 * wind,
        _ => 1.35 * wind,
    };
    let frame = ((t * speed) as usize) % sheet.frames.max(1);
    let tint = if equipped_decor == "decor_maple_lamp"
        && matches!(tod, TimeOfDay::Evening | TimeOfDay::Night)
    {
        None
    } else {
        Some(tod)
    };
    fb.blit_sprite(sheet, frame, dx, dy, tint);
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
fn tint_rgb(rgb: [u8; 3], tod: TimeOfDay) -> [u8; 3] {
    let c = apply_time_tint([rgb[0], rgb[1], rgb[2], 255], tod);
    [c[0], c[1], c[2]]
}

#[inline]
fn gorge_pond_depth(lx: i32, ly: i32) -> f32 {
    let fx = lx as f32;
    let fy = ly as f32;

    // Luminous shallow pale white-sand bars hugging front-left bay, right headland & waterfall toe
    let dx_s1 = (fx - 36.0) / 34.0;
    let dy_s1 = (fy - 76.0) / 14.0;
    let shoal_left = (-(dx_s1 * dx_s1 + dy_s1 * dy_s1)).exp();

    let dx_s2 = (fx - 114.0) / 24.0;
    let dy_s2 = (fy - 75.0) / 14.0;
    let shoal_right = (-(dx_s2 * dx_s2 + dy_s2 * dy_s2)).exp();

    let dx_wf = (fx - 62.0) / 18.0;
    let dy_wf = (fy - 57.0) / 7.5;
    let shoal_wf = (-(dx_wf * dx_wf + dy_wf * dy_wf)).exp();

    // Smooth calm deep emerald-teal center pocket beneath & slightly right of the boat
    let dx_dp = (fx - 82.0) / 32.0;
    let dy_dp = (fy - 69.0) / 13.0;
    let deep_pocket = (-(dx_dp * dx_dp + dy_dp * dy_dp)).exp();

    (0.42 + 0.44 * deep_pocket - 0.52 * shoal_left - 0.42 * shoal_right - 0.28 * shoal_wf)
        .clamp(0.0, 1.0)
}

#[inline]
fn is_gorge_pond_pixel(fb: &Framebuffer, ox: i32, oy: i32, lx: i32, ly: i32) -> bool {
    if !(54..87).contains(&ly) || !(4..176).contains(&lx) {
        return false;
    }
    if ly < 56 && !(50..=76).contains(&lx) {
        return false;
    }
    let t = (ly as f32 - 53.0) / 34.0;
    let left_curve = 16.0 - 9.5 * t.powf(0.85) + 1.2 * (ly as f32 * 0.30).sin();
    let right_curve = 160.0 + 7.5 * t.powf(0.75) + 1.2 * (ly as f32 * 0.28).cos();
    let fx = lx as f32;
    fx >= left_curve && fx <= right_curve && fb.alpha_at(ox + lx, oy + ly) == 255
}

/// Silky smooth crystal-clear mountain spring water for Bamboo Mist Gorge (V4c).
/// 100% opaque (`alpha == 255`) to Windows while creating the optical illusion of glassy
/// translucent water revealing pale white sand, 5 smooth rounded submerged stones,
/// 5 pale pebbles, feathered boat & lily-pad underwater shadows, and soft localized
/// waterfall plunge-pool foam. Strictly writes ONLY onto already-opaque pond pixels!
fn render_crystal_clear_spring_water(
    fb: &mut Framebuffer,
    ox: i32,
    oy: i32,
    tod: TimeOfDay,
    t: f64,
) {
    // --- SUB-LAYER A: Silky Smooth Riverbed (Pale White Sand -> Warm Wet Sand -> Deep Bed) ---
    let (bed_shallow, bed_mid, bed_deep): ([u8; 3], [u8; 3], [u8; 3]) = match tod {
        TimeOfDay::Morning => ([0xF5, 0xEA, 0xD2], [0xD0, 0xC8, 0xAC], [0x3A, 0x62, 0x66]),
        TimeOfDay::Day => ([0xF2, 0xE6, 0xCE], [0xCC, 0xC6, 0xA8], [0x36, 0x5E, 0x62]),
        TimeOfDay::Evening => ([0xE8, 0xCE, 0xAE], [0xB8, 0xA4, 0x8A], [0x32, 0x4E, 0x58]),
        TimeOfDay::Night => ([0x92, 0xA4, 0xAC], [0x5A, 0x72, 0x82], [0x1E, 0x36, 0x4A]),
    };

    for ly in 54..87 {
        for lx in 4..176 {
            if !is_gorge_pond_pixel(fb, ox, oy, lx, ly) {
                continue;
            }
            let d = gorge_pond_depth(lx, ly);
            let col = if d < 0.48 {
                lerp_rgb(bed_shallow, bed_mid, d / 0.48)
            } else {
                lerp_rgb(bed_mid, bed_deep, (d - 0.48) / 0.52)
            };
            fb.put_pixel(ox + lx, oy + ly, [col[0], col[1], col[2], 255]);
        }
    }

    // Curated minimal smooth submerged river stones (5 softly feathered rounded stones, zero ink outlines)
    let stones: [(i32, i32, i32, i32, bool); 5] = [
        (31, 80, 5, 3, false),
        (46, 74, 4, 2, true),
        (56, 82, 5, 2, false),
        (109, 77, 5, 3, true),
        (119, 69, 4, 2, true),
    ];
    let stone_shadow = tint_rgb([0x28, 0x48, 0x56], tod);
    for (cx, cy, rx, ry, is_pale) in stones {
        let (top_c, bot_c) = if is_pale {
            (tint_rgb([0xEA, 0xDF, 0xC6], tod), tint_rgb([0x88, 0x8B, 0x8E], tod))
        } else {
            (tint_rgb([0x8A, 0x94, 0x8C], tod), tint_rgb([0x4E, 0x58, 0x62], tod))
        };
        let frx = (rx as f32).max(1.0);
        let fry = (ry as f32).max(1.0);
        for dy in -(ry + 1)..=(ry + 1) {
            for dx in -(rx + 1)..=(rx + 1) {
                let lx = cx + dx;
                let ly = cy + dy;
                if !is_gorge_pond_pixel(fb, ox, oy, lx, ly) {
                    continue;
                }
                let dist = (dx as f32 / frx).powi(2) + (dy as f32 / fry).powi(2);
                if dist <= 1.0 {
                    let st_t = ((dy as f32 + fry) / (2.0 * fry)).clamp(0.0, 1.0);
                    let scol = lerp_rgb(top_c, bot_c, st_t);
                    let edge_a = if dist < 0.70 { 0.85 } else { 0.55 };
                    fb.blend_opaque_pixel(ox + lx, oy + ly, scol, edge_a);
                } else if dist <= 1.38 && dy >= 0 {
                    fb.blend_opaque_pixel(ox + lx, oy + ly, stone_shadow, 0.22);
                }
            }
        }
    }

    // 5 tiny soft pale pebbles resting on the white sand shallows
    let pebble_hi = tint_rgb([0xF5, 0xEC, 0xD6], tod);
    let pebble_lo = tint_rgb([0xA6, 0xA8, 0x9E], tod);
    for (px, py) in [(27, 73), (38, 82), (43, 68), (104, 81), (114, 73)] {
        if is_gorge_pond_pixel(fb, ox, oy, px, py) {
            fb.blend_opaque_pixel(ox + px, oy + py, pebble_hi, 0.72);
        }
        if is_gorge_pond_pixel(fb, ox, oy, px + 1, py) {
            fb.blend_opaque_pixel(ox + px + 1, oy + py, pebble_lo, 0.55);
        }
    }

    // Smooth underwater shadows (boat hull + lily pad + gentle shoreline foliage reflection)
    let shadow_col = tint_rgb([0x1C, 0x3B, 0x46], tod);
    // Boat submerged shadow (~3px below hull, silky feathered oval)
    for ly in 65..75 {
        for lx in 60..103 {
            let nx = (lx as f32 - 81.5) / 21.0;
            let ny = (ly as f32 - 70.0) / 4.5;
            let r2 = nx * nx + ny * ny;
            if r2 < 1.0 && is_gorge_pond_pixel(fb, ox, oy, lx, ly) {
                fb.blend_opaque_pixel(ox + lx, oy + ly, shadow_col, 0.36 * (1.0 - r2));
            }
        }
    }
    // Lily pad submerged shadow (~2px below floating lily pad)
    for ly in 77..83 {
        for lx in 94..113 {
            let nx = (lx as f32 - 103.5) / 9.0;
            let ny = (ly as f32 - 80.0) / 2.8;
            let r2 = nx * nx + ny * ny;
            if r2 < 1.0 && is_gorge_pond_pixel(fb, ox, oy, lx, ly) {
                fb.blend_opaque_pixel(ox + lx, oy + ly, shadow_col, 0.30 * (1.0 - r2));
            }
        }
    }
    // Silky soft green bank reflection right along top shoreline (y=54..62)
    let refl_col = tint_rgb([0x28, 0x56, 0x46], tod);
    for lx in 8..172 {
        let edge_y = 58.0 + 1.5 * (lx as f32 * 0.16).sin();
        for ly in 54..63 {
            if (ly as f32) < edge_y + 3.0 && is_gorge_pond_pixel(fb, ox, oy, lx, ly) {
                let t_fade = (1.0 - (ly as f32 - 54.0) / (edge_y - 51.0)).max(0.0);
                fb.blend_opaque_pixel(ox + lx, oy + ly, refl_col, 0.36 * t_fade);
            }
        }
    }

    // --- SUB-LAYER B: Silky Translucent Crystal Aqua-Jade Glaze ---
    let (shallow_g, deep_g): ([u8; 3], [u8; 3]) = match tod {
        TimeOfDay::Morning => ([0x6C, 0xCC, 0xC2], [0x32, 0x7E, 0x84]),
        TimeOfDay::Day => ([0x62, 0xC6, 0xBC], [0x2D, 0x7A, 0x80]),
        TimeOfDay::Evening => ([0x68, 0xAE, 0xA4], [0x30, 0x62, 0x6E]),
        TimeOfDay::Night => ([0x34, 0x70, 0x7A], [0x1B, 0x3E, 0x52]),
    };

    for ly in 54..87 {
        for lx in 4..176 {
            if !is_gorge_pond_pixel(fb, ox, oy, lx, ly) {
                continue;
            }
            let d = gorge_pond_depth(lx, ly);
            let gcol = lerp_rgb(shallow_g, deep_g, d);
            // Smooth translucent water opacity: 0.50 in shallows -> 0.74 in deep center
            let glaze_a = 0.50 + 0.24 * d;
            fb.blend_opaque_pixel(ox + lx, oy + ly, gcol, glaze_a);
        }
    }

    // --- SUB-LAYER C: Soft Localized Waterfall Plunge Foam + 5 Glassy Horizontal Surface Glints ---
    let foam_hi = tint_rgb([0xCB, 0xE3, 0xE6], tod);
    let foam_pulse = (1.0 + 0.08 * (t * 2.8).sin()) as f32;
    let ring_shift = (0.04 * (t * 2.2).cos()) as f32;
    for ly in 54..62 {
        for lx in 47..78 {
            if !is_gorge_pond_pixel(fb, ox, oy, lx, ly) {
                continue;
            }
            let rx = (lx as f32 - 62.0) / (14.0 * foam_pulse);
            let ry = (ly as f32 - 54.5) / (5.0 * foam_pulse);
            let r2 = rx * rx + ry * ry;
            if r2 < 0.42 {
                fb.blend_opaque_pixel(ox + lx, oy + ly, foam_hi, 0.62 * (1.0 - r2 / 0.42));
            } else if r2 > (0.55 + ring_shift) && r2 < (0.78 + ring_shift) {
                fb.blend_opaque_pixel(ox + lx, oy + ly, foam_hi, 0.28);
            }
        }
    }

    // 5 serene, softly tapered horizontal glassy surface glints
    let (spec_col, spec_a): ([u8; 3], f32) = match tod {
        TimeOfDay::Morning | TimeOfDay::Day => ([0xEC, 0xFB, 0xF7], 0.36),
        TimeOfDay::Evening => ([0xF7, 0xEB, 0xD2], 0.28),
        TimeOfDay::Night => ([0xCB, 0xE3, 0xE6], 0.24),
    };
    let glints: [(i32, i32, i32, f64); 5] = [
        (29, 63, 7, 0.0),
        (43, 77, 8, 1.3),
        (85, 65, 7, 2.5),
        (73, 81, 8, 3.7),
        (112, 68, 5, 4.9),
    ];
    for (gx, gy, glen, phase) in glints {
        let drift = ((t * 0.65 + phase).sin() * 1.0).round() as i32;
        let x0 = gx + drift;
        for i in 0..glen {
            let xx = x0 + i;
            if is_gorge_pond_pixel(fb, ox, oy, xx, gy) {
                let end_fade = if i == 0 || i == glen - 1 { 0.55 } else { 1.0 };
                fb.blend_opaque_pixel(ox + xx, oy + gy, spec_col, spec_a * end_fade);
            }
        }
    }
}

/// Serene Night-only Stone Toro radial lantern glow & subtle warm golden water shimmer for
/// Bamboo Mist Gorge (V4c — zero diagonal god-rays, zero moonbeams, zero pollen noise!).
/// Strictly blends onto already-opaque diorama pixels (`alpha == 255`), preserving hard
/// binary window alpha (`0` or `255`) for Windows click-through!
fn render_bamboo_gorge_lighting(
    fb: &mut Framebuffer,
    ox: i32,
    oy: i32,
    tod: TimeOfDay,
    t: f64,
) {
    if tod != TimeOfDay::Night {
        return;
    }

    let flicker = (0.94 + 0.06 * (t * 4.0).sin()) as f32;
    for ly in 36..(MIN_H as i32 - 4) {
        let py = oy + ly;
        let dy = (ly as f32 - 57.0) * 0.92;
        for lx in 126..(MIN_W as i32) {
            let px = ox + lx;
            if fb.alpha_at(px, py) != 255 {
                continue;
            }
            let dx = (lx as f32 - 158.0) * 0.85;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist > 2.2 && dist < 26.0 {
                let falloff = (1.0 - dist / 26.0).powf(1.65) * 0.42 * flicker;
                fb.blend_opaque_pixel(px, py, [0xF0, 0xB9, 0x54], falloff);
            }
        }
    }

    // Subtle warm golden Stone Toro lantern reflection on the calm dark jade water
    let glint_shift = ((t * 1.4).sin() * 0.8).round() as i32;
    for xx in (111 + glint_shift)..(120 + glint_shift) {
        fb.blend_opaque_pixel(ox + xx, oy + 74, [0xF0, 0xB9, 0x54], 0.58);
    }
    for xx in (113 - glint_shift)..(119 - glint_shift) {
        fb.blend_opaque_pixel(ox + xx, oy + 76, [0xF0, 0xB9, 0x54], 0.40);
    }
}


