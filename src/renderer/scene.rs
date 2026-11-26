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

    match tod {
        TimeOfDay::Morning => {
            // Warm sunrise sun peeking inside the off-center left-mid rocky river gorge (FULL BRIGHT)
            fb.blit_sprite(celestials, 0, ox + 38, oy + 23, None);
            // Two soft slow-drifting morning clouds (clear of pine spire & top-right Peek Mode clock!)
            let c1_x = ox + 30 + ((t * 0.20).sin() * 5.0).round() as i32;
            let c2_x = ox + 74 + ((t * 0.16).cos() * 6.0).round() as i32;
            fb.blit_sprite(clouds, 0, c1_x, oy + 2, Some(tod));
            fb.blit_sprite(clouds, 1, c2_x, oy + 6, Some(tod));
        }
        TimeOfDay::Day => {
            // Crisp cozy daytime clouds drifting gently above the gorge & peaks
            let c1_x = ox + 32 + ((t * 0.20).sin() * 6.0).round() as i32;
            let c2_x = ox + 74 + ((t * 0.15).cos() * 6.0).round() as i32;
            fb.blit_sprite(clouds, 0, c1_x, oy + 2, None);
            fb.blit_sprite(clouds, 1, c2_x, oy + 6, None);
        }
        TimeOfDay::Evening => {
            // Rich golden-coral sunset sun sinking into the off-center rocky gorge (FULL BRIGHT)
            fb.blit_sprite(celestials, 1, ox + 38, oy + 25, None);
            // Warm sunset-tinted clouds
            let c1_x = ox + 29 + ((t * 0.18).sin() * 5.0).round() as i32;
            let c2_x = ox + 73 + ((t * 0.14).cos() * 6.0).round() as i32;
            fb.blit_sprite(clouds, 0, c1_x, oy + 3, Some(tod));
            fb.blit_sprite(clouds, 1, c2_x, oy + 7, Some(tod));
        }
        TimeOfDay::Night => {
            // Luminous crescent moon & companion stars floating above the gorge (FULL BRIGHT)
            let moon_frame = 2 + (((t * 1.2) as usize) % 2);
            fb.blit_sprite(celestials, moon_frame, ox + 42, oy + 3, None);
            // Scattered subtle twinkling pixel stars above the peaks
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
    // Layer 1 — Biome Mountains / Karst Gorge Cliffs (180x44 at (0, 14))
    // -------------------------------------------------------------------------
    let mountains_sheet = assets.get(biome_def.mountains_sprite);
    if is_misty {
        fb.blit_sprite_aerial_haze(mountains_sheet, 0, ox, oy + 14, tod, 1.08);
        // Mist Plane 1 — Far valley & mountain foothill blanket (BEHIND forest & riverbank!)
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
    } else if has_ambient_mist {
        // Bamboo Mist Gorge keeps a gentle serene canyon veil even on Sunny/Breezy days!
        fb.blit_sprite_aerial_haze(mountains_sheet, 0, ox, oy + 14, tod, 0.35);
        fb.blit_mist_translucent(
            mist_low,
            mist_f0,
            ox + 26 + mist_d1,
            oy + 34,
            0.55,
            tod,
            false,
            false,
            ox,
            oy,
        );
        fb.blit_mist_translucent(
            mist_wisp,
            mist_f1,
            ox + 78 - mist_d1,
            oy + 36,
            0.52,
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
    // Layer 2 — Organic Midground Biome Riverbanks & Winding Gorge (180x90)
    // -------------------------------------------------------------------------
    fb.blit_sprite(assets.get(biome_def.bg_sprite), 0, ox, oy, Some(tod));

    // -------------------------------------------------------------------------
    // Layer 3 — Dense Multi-Layered Animated Foliage (per-biome composition!)
    // -------------------------------------------------------------------------
    let tree_sheet = assets.get("scenery_tree_cozy");
    let pine_sheet = assets.get("scenery_tree_pine");
    let bamboo_sheet = assets.get("scenery_bamboo");
    let reeds_sheet = assets.get("scenery_reeds");
    let bush_sheet = assets.get("scenery_bush_lush");
    let vines_sheet = assets.get("scenery_hanging_vines");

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
    let bamboo_f2 = (((t * 1.45 * wind) as usize) + 3) % bamboo_sheet.frames.max(1);
    let bamboo_f3 = ((t * 1.75 * wind) as usize) % bamboo_sheet.frames.max(1);
    let left_reeds_f = ((t * 2.0 * wind) as usize) % reeds_sheet.frames.max(1);
    let mid_reeds_f = (((t * 1.9 * wind) as usize) + 1) % reeds_sheet.frames.max(1);
    let right_reeds_f = (((t * 2.15 * wind) as usize) + 2) % reeds_sheet.frames.max(1);
    let bush_a_f = ((t * 1.3 * wind) as usize) % bush_sheet.frames.max(1);
    let bush_b_f = (((t * 1.15 * wind) as usize) + 1) % bush_sheet.frames.max(1);
    let vine_f = ((t * 1.5 * wind) as usize) % vines_sheet.frames.max(1);

    match biome {
        BiomeId::CozyRiverbank => {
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
            // Layer 3a — Back misty bamboo groves flanking the steep karst gorge!
            let back_haze = if is_misty { 0.48 } else { 0.22 };
            fb.blit_sprite_aerial_haze(bamboo_sheet, bamboo_f2, ox + 15, oy + 8, tod, back_haze);
            fb.blit_sprite_aerial_haze(bamboo_sheet, bamboo_f3, ox + 88, oy + 13, tod, back_haze);
            fb.blit_sprite_aerial_haze(bamboo_sheet, bamboo_f, ox + 120, oy + 10, tod, back_haze);

            // Soft mid-grove mist ribbon threading between back & front bamboo stalks
            let mid_mist_density = if is_misty { 0.74 } else { 0.42 };
            fb.blit_mist_translucent(
                mist_low,
                mist_f0,
                ox + 4 + mist_d2,
                oy + 35,
                mid_mist_density,
                tod,
                false,
                false,
                ox,
                oy,
            );
            fb.blit_mist_translucent(
                mist_low,
                mist_f1,
                ox + 88 - mist_d2,
                oy + 34,
                mid_mist_density,
                tod,
                true,
                false,
                ox,
                oy,
            );

            // Layer 3b — Lush foreground swaying Bamboo stands, hanging cliff vines & mossy ferns!
            fb.blit_sprite(bamboo_sheet, bamboo_f, ox + 2, oy + 12, Some(tod));
            fb.blit_sprite(vines_sheet, vine_f, ox + 12, oy + 35, Some(tod));
            fb.blit_sprite(bush_sheet, bush_a_f, ox + 16, oy + 42, Some(tod));
            fb.blit_sprite(reeds_sheet, left_reeds_f, ox + 28, oy + 35, Some(tod));

            fb.blit_sprite(reeds_sheet, mid_reeds_f, ox + 96, oy + 35, Some(tod));
            fb.blit_sprite(bush_sheet, bush_b_f, ox + 106, oy + 41, Some(tod));
            fb.blit_sprite(bamboo_sheet, bamboo_f3, ox + 134, oy + 9, Some(tod));
            fb.blit_sprite(bamboo_sheet, bamboo_f2, ox + 151, oy + 14, Some(tod));
            fb.blit_sprite(vines_sheet, vine_f, ox + 138, oy + 37, Some(tod));
            fb.blit_sprite(reeds_sheet, right_reeds_f, ox + 115, oy + 35, Some(tod));
            fb.blit_sprite(bush_sheet, bush_a_f, ox + 154, oy + 43, Some(tod));
        }
    }

    // -------------------------------------------------------------------------
    // Layer 4 — Organic-Masked Calm River Water (4 frames @ 2 FPS)
    // + Subtle Celestial Water Shimmer + Weather Ripples + Frenzy School + Jumping Fish!
    // -------------------------------------------------------------------------
    let water_frame = ((t * 2.0) as usize) % 4;
    fb.blit_sprite(
        assets.get("scenery_river_water"),
        water_frame,
        ox,
        oy + 54,
        Some(tod),
    );
    render_river_bend_shimmer(fb, ox, oy, tod, t);

    // Cozy Rain surface water rings
    if weather == WeatherKind::CozyRain {
        let rain_rings: [(i32, i32, f64); 4] = [
            (28, 72, 0.0),
            (66, 78, 0.45),
            (108, 68, 0.90),
            (132, 76, 1.35),
        ];
        for (rx, ry, offset) in rain_rings {
            let phase = ((t * 2.4 + offset) % 1.0) * 3.0;
            let step = phase as i32;
            let half = 2 + step * 2;
            let col = if step == 0 {
                palette::CREAM_PAPER
            } else {
                palette::WATER_FOAM
            };
            fb.fill_rect(ox + rx - half, oy + ry, 2, 1, col);
            fb.fill_rect(ox + rx + half - 1, oy + ry, 2, 1, col);
            if step == 0 {
                fb.put_pixel(ox + rx, oy + ry - 1, palette::WATER_FOAM);
            }
        }
    }

    // River Frenzy shimmering golden-foam school ripples in the river casting zone!
    if frenzy {
        let f_tick = (t * 6.0) as i32;
        let school_pts: [(i32, i32, i32); 4] = [
            (24, 62, 0),
            (38, 69, 1),
            (31, 74, 2),
            (46, 65, 3),
        ];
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
    for li in 0..leaf_count {
        let off = (li as f64) * 47.0;
        let leaf_frame = (((t * 3.5) as usize) + li) % leaf_sheet.frames.max(1);
        let leaf_cycle = (t * leaf_spd + off) % 148.0;
        let leaf_x = ox + 150 - (leaf_cycle as i32);
        let base_y = 14 + (li as i32) * 9;
        let leaf_y =
            oy + base_y + (((t * 2.4 + off).sin() * 4.0) as i32) + ((leaf_cycle * 0.11) as i32);
        if leaf_x >= ox + 14 && leaf_x <= ox + 160 && leaf_y < oy + 52 {
            fb.blit_sprite(leaf_sheet, leaf_frame, leaf_x, leaf_y, Some(tod));
        }
    }

    if weather == WeatherKind::CozyRain {
        let rain = assets.get("fx_raindrop");
        for i in 0..9 {
            let phase = (t * 74.0 + (i as f64) * 19.0) % 64.0;
            let rx =
                ox + 16 + ((i * 21 + ((t * 16.0) as usize)) % 146) as i32 - (phase * 0.35) as i32;
            let ry = oy + (phase as i32);
            if rx >= ox + 8 && rx < ox + 168 && ry < oy + 58 {
                fb.blit_sprite(rain, 0, rx, ry, Some(tod));
            }
        }
    }

    if is_misty {
        // Mist Plane 3 — Wide rolling river-corridor fog hugging reeds & river surface
        // (BEHIND boat, angler, and wooden dock for rich 3D depth separation!)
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

    // -------------------------------------------------------------------------
    // Layer 6 — Modular Boat (Lv.1-3), Angler + Modular Rod, Fishing Line, Bobber & Splash
    // -------------------------------------------------------------------------
    let boat_frame = ((t * 2.0) as usize) % 2;
    let boat_bob = boat_frame as i32;
    let boat_sprite_id = &state.cfg.boat_for_level(state.save.boat_level).sprite_id;
    fb.blit_sprite(
        assets.get(boat_sprite_id),
        boat_frame,
        ox + 48,
        oy + 48,
        Some(tod),
    );
    // Warm golden bow-lantern water reflection for Lv.3 Lantern Sampan at night
    if state.save.boat_level >= 3 && tod == TimeOfDay::Night {
        let bt = (t * 2.0) as i32;
        let w = if (bt % 2) == 0 { 0 } else { 1 };
        fb.fill_rect(ox + 50 + w, oy + 71, 4, 1, palette::HONEY_GLOW);
        fb.fill_rect(ox + 49, oy + 73, 5, 1, palette::AMBER_GOLD);
        fb.fill_rect(ox + 51 - w, oy + 75, 3, 1, palette::AMBER_GOLD);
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
    let char_x = ox + 56;
    let char_y = oy + 26 + boat_bob;

    let rod_sprite_id = &state.cfg.rod_for_level(state.save.rod_level).sprite_id;
    let rod_sheet = assets.get(rod_sprite_id);
    let rod_frame = rod_state_base + (char_frame % 4);

    if rod_behind {
        fb.blit_sprite(rod_sheet, rod_frame, char_x, char_y, Some(tod));
    }
    fb.blit_sprite(char_sheet, char_frame, char_x, char_y, Some(tod));
    draw_angler_hat_overlay(
        fb,
        assets,
        &state.save.equipped_hat,
        &state.fishing.phase,
        char_frame,
        char_x,
        char_y,
        tod,
    );
    if !rod_behind {
        fb.blit_sprite(rod_sheet, rod_frame, char_x, char_y, Some(tod));
    }

    // Procedural 1px crisp fishing line connecting rod tip to prop_bobber
    // Bobber shifted slightly right to (30, 63) for clean clearance from lush left bank boulders!
    let bobber_frame = ((t * 3.0) as usize) % 2;
    let bite_dip = if state.fishing.is_biting() { 2 } else { 0 };
    let bobber_x = ox + 30;
    let bobber_y = oy + 63 + bite_dip;

    if state.fishing.bobber_visible() {
        if let Some((tx, ty)) = rod_tip_local {
            let line_col = if tod == TimeOfDay::Night {
                palette::PARCHMENT_MID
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
    }

    if state.fishing.bobber_visible() {
        if state.fishing.is_biting() {
            // Animated water-foam bite ripples around dipping bobber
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
            ox + 26,
            oy + 57,
            Some(tod),
        );
    }

    // -------------------------------------------------------------------------
    // Layer 7 — Foreground Organic Shoreline Framing (Left Bush/Boulders + Right Dock)
    // Eliminates flat vertical side cuts completely while keeping bottom flat!
    // -------------------------------------------------------------------------
    let left_bush_f = ((t * 1.5 * wind) as usize) % bush_sheet.frames.max(1);
    fb.blit_sprite(bush_sheet, left_bush_f, ox + 1, oy + 55, Some(tod));
    fb.blit_sprite(
        assets.get("scenery_rock_mossy"),
        0,
        ox + 2,
        oy + 70,
        Some(tod),
    );

    // Biome Dock (wooden cedar pier or lashed bamboo pier, anchored at (114, 38))
    fb.blit_sprite(assets.get(biome_def.dock_sprite), 0, ox + 114, oy + 38, Some(tod));

    // Phase 4C: Equipped Cozy Dock Decor resting flush on pier planks!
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

    // Layer 7b — Clickable Mascot Frog "Si Kodock" perched on left boulder or wooden dock!
    if let Some(frog) = state.wildlife.frog {
        let (fx, fy, f_frame, flip_x) = frog.render_pose();
        fb.blit_sprite_flipped(
            assets.get("fx_frog"),
            f_frame,
            ox + fx,
            oy + fy,
            Some(tod),
            flip_x,
        );
        if frog.is_clickable() {
            // Subtle golden sparkle cue showing Si Kodock offers a cozy Blessing click!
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
    // Layer 8 — Dock Lantern at (152, 28): Day=Frame 0 (tinted), Night=Frames 1..2 FULL BRIGHT
    // -------------------------------------------------------------------------
    let lantern_sheet = assets.get("prop_lantern");
    if tod == TimeOfDay::Night {
        let lf = 1 + (((t * 4.0) as usize) % 2);
        fb.blit_sprite(lantern_sheet, lf, ox + 152, oy + 28, None);
    } else {
        fb.blit_sprite(lantern_sheet, 0, ox + 152, oy + 28, Some(tod));
    }

    // Mist Plane 4 — Silky low-lying foreground mist ribbons gliding smoothly across
    // the lower river surface & pier pilings (translucent so wood & lantern glow show through!)
    if is_misty {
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
        fb.blit_sprite(assets.get("vfx_alert"), af, ox + 68, oy + 12, None);
        // Optional Quick-Hook hitboxes (clicking !, angler, or bobber during bite window)
        hits.push(HitRect::new(ox + 22, oy + 54, 24, 20, UiAction::QuickHook));
        hits.push(HitRect::new(ox + 56, oy + 10, 28, 44, UiAction::QuickHook));
    } else if state.fishing.phase == FishingPhase::BreakCoffee && !state.meeting_stealth_active {
        // Optional cozy manual cast by clicking the calm river casting zone while resting
        hits.push(HitRect::new(ox + 22, oy + 54, 30, 22, UiAction::ManualCast));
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
        fb.blit_sprite(
            assets.get(sprite_id),
            0,
            ox + 64,
            oy + 8 + float_dy,
            None,
        );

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
                ox + 66,
                oy + 2 + float_dy,
                None,
            );
            if *perfect_hook || *grade >= 3 || rarity == "Mythic" {
                let spf2 = (spf + 2) % 4;
                fb.blit_sprite(
                    assets.get("vfx_sparkle"),
                    spf2,
                    ox + 55,
                    oy + 10 + float_dy,
                    None,
                );
            }
        }

        // Crisp celebration micro-badge (HOOK! / NEW! / REC!) + Trophy star pips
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
            font::draw_text_outlined(fb, ox + 82, oy + 6 + float_dy, lbl, col, palette::INK_PLUM);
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
                oy + 15 + float_dy
            } else {
                oy + 11 + float_dy
            };
            font::draw_text_outlined(fb, ox + 82, sy, stars, star_col, palette::INK_PLUM);
        }
    }

    if state.external_sparkle_timer > 0.0 {
        let spf = ((t * 8.0) as usize) % 4;
        fb.blit_sprite(assets.get("vfx_sparkle"), spf, ox + 66, oy + 14, None);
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

    // Peek Mode micro-toolbar on mouse hover in Minimized 180x90 mode
    if allow_peek_toolbar && state.ui_mode == UiMode::Minimized && state.hovered {
        let icons = assets.get("ui_icons");
        let clock = state.timer.display_clock();
        let s = crate::core::i18n::strings(state.locale);

        let clock_w = font::measure_text(&clock);
        let clock_x = ox + 128 - clock_w - 3;
        font::draw_text_outlined(
            fb,
            clock_x,
            oy + 5,
            &clock,
            palette::CREAM_PAPER,
            palette::INK_PLUM,
        );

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
        let pin_icon = if pinned { 9 } else { 8 };
        fb.blit_sprite(icons, pin_icon, pin_x + 1, pin_y + 1, None);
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
        let pp_icon = if state.timer.running { 1 } else { 0 };
        fb.blit_sprite(icons, pp_icon, pp_x + 1, pp_y + 1, None);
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
        fb.blit_sprite(icons, 2, ex_x + 1, ex_y + 1, None);
        hits.push(HitRect::new(ex_x, ex_y, 14, 14, UiAction::ToggleExpand));

        // 150ms hover tooltip bubble for the 3 primary display buttons (Pin / Focus / Maximize)
        if state.hovered_action_timer >= 0.15 {
            let tip_info: Option<(&str, i32)> = match state.hovered_action {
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
                let bw = tw + 8;
                let bh = 13;
                let min_bx = (ox + 2).max(1);
                let max_bx = (ox + MIN_W as i32 - bw - 2).min(fb.width as i32 - bw - 1).max(min_bx);
                let bx = (anchor_cx - bw / 2).clamp(min_bx, max_bx);
                let by = oy + 19;

                // Crisp upward 3px caret pointing right at the hovered button center
                let caret_x = anchor_cx.clamp(bx + 3, bx + bw - 4);
                fb.put_pixel(caret_x, by - 2, palette::INK_PLUM);
                fb.put_pixel(caret_x - 1, by - 1, palette::INK_PLUM);
                fb.put_pixel(caret_x, by - 1, palette::DEEP_SLATE);
                fb.put_pixel(caret_x + 1, by - 1, palette::INK_PLUM);

                fb.fill_rect(bx, by, bw, bh, palette::DEEP_SLATE);
                fb.stroke_rect(bx, by, bw, bh, palette::INK_PLUM);
                fb.fill_rect(bx + 1, by + 1, (bw - 2).max(0), 1, palette::OAK_WARM);
                // Re-open caret interior through the top border for seamless bubble shape
                fb.put_pixel(caret_x, by, palette::DEEP_SLATE);
                font::draw_text(fb, bx + 4, by + 3, label, palette::CREAM_PAPER);
            }
        }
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

/// Phase 4C: Renders a custom crafted Angler hat (16x16) seamlessly aligned over the
/// Angler's head across all 5 animation states (`Waiting`, `BreakCoffee`, `Casting`,
/// `Reeling`, `Caught`). Skips when `hat_straw` (default bucket hat) is active since
/// it is already baked into `char_angler_*`.
#[allow(clippy::too_many_arguments)]
pub fn draw_angler_hat_overlay(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    equipped_hat: &str,
    phase: &FishingPhase,
    char_frame: usize,
    char_x: i32,
    char_y: i32,
    tod: TimeOfDay,
) {
    if equipped_hat.is_empty() || equipped_hat == "hat_straw" || equipped_hat == "none" {
        return;
    }
    let f = char_frame % 4;
    let (body_dx, head_y_off) = match phase {
        FishingPhase::Waiting | FishingPhase::BreakCoffee => [(0, 0), (0, 0), (0, 1), (0, 0)][f],
        FishingPhase::Casting => [(1, 0), (0, -1), (-1, 0), (0, 0)][f],
        FishingPhase::Reeling => [(1, 0), (2, -1), (1, 0), (2, 0)][f],
        FishingPhase::Caught { .. } => [(0, 0), (0, -2), (0, -1), (0, 0)][f],
    };
    let sheet = assets.get(equipped_hat);
    fb.blit_sprite(
        sheet,
        0,
        char_x + 8 + body_dx,
        char_y + 3 + head_y_off,
        Some(tod),
    );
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
        "bobber_duck" | "bobber_lotus" => {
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
    fb.blit_sprite(sheet, frame, dx, dy, Some(tod));
}

