//! Feature 27 — Cozy Room Multiplayer Diorama Renderer (Host + up to 3 Visible Guests).
//!
//! ARCHITECTURE & MAINTENANCE INVARIANTS:
//! - Strictly pure-Rust CPU framebuffer, `Cozy Riverbank 24` palette (zero `#000000`),
//!   and 100% hard binary window alpha (`0` or `255`).
//! - Every pixel is vertically clipped to `[min_y, max_y)` so tall 135px biomes (`MapleVale`,
//!   `FrostpineValley`) work cleanly in both Expanded (90px crop) and Peek (135px full).
//! - Privacy guards: skips rendering completely when `state.should_hide_mp_guests()` is true
//!   (Meeting Stealth or Deep Work Hide-Guests). Speech bubbles also honor `mp_mute_chat`.

use crate::assets::sprite::{apply_time_tint, SpriteSheet};
use crate::assets::AssetBank;
use crate::core::biome::BiomeId;
use crate::core::fishing::FishingPhase;
use crate::core::state::{GameState, TimeOfDay};
use crate::net::room::GuestAnglerSlot;
use crate::renderer::font;
use crate::renderer::palette;
use crate::renderer::wardrobe as wardrobe_gfx;
use crate::renderer::Framebuffer;

#[derive(Debug, Clone, Copy)]
pub struct GuestAnchor {
    /// Local X relative to diorama origin `ox` (`0..180`).
    pub x: i32,
    /// Local Y relative to biome `base_y` (`0..90` for classic biomes, `0..135` for tall biomes).
    pub y: i32,
    /// If true, guest faces RIGHT (mirrored Paper-Doll + Rod).
    pub flip_x: bool,
    /// Whether this spot floats on a boat (`boat_lv1..3`) or sits/stands on the bank/dock.
    pub has_boat: bool,
    /// Local bobber X relative to `ox`.
    pub bobber_x: i32,
    /// Local bobber Y relative to `base_y`.
    pub bobber_y: i32,
}

/// Exact non-overlapping 3-guest anchor slots across all 5 Codock biomes.
/// Carefully placed to avoid Host Angler, Si Kodock, Deer, Fox, Capybara, and Shima-Enaga.
pub fn guest_anchors(biome: BiomeId) -> [GuestAnchor; 3] {
    match biome {
        BiomeId::CozyRiverbank => [
            // Slot 0: Right wooden dock front companion facing left
            GuestAnchor {
                x: 112,
                y: 23,
                flip_x: false,
                has_boat: false,
                bobber_x: 86,
                bobber_y: 62,
            },
            // Slot 1: Far-left boat facing right
            GuestAnchor {
                x: 10,
                y: 28,
                flip_x: true,
                has_boat: true,
                bobber_x: 44,
                bobber_y: 66,
            },
            // Slot 2: Right wooden dock back companion facing left
            GuestAnchor {
                x: 138,
                y: 23,
                flip_x: false,
                has_boat: false,
                bobber_x: 102,
                bobber_y: 65,
            },
        ],
        BiomeId::BambooMistGorge => [
            // Slot 0: Right misty stone bank facing left
            GuestAnchor {
                x: 116,
                y: 25,
                flip_x: false,
                has_boat: false,
                bobber_x: 90,
                bobber_y: 65,
            },
            // Slot 1: Left turquoise river boat facing right
            GuestAnchor {
                x: 10,
                y: 30,
                flip_x: true,
                has_boat: true,
                bobber_x: 46,
                bobber_y: 68,
            },
            // Slot 2: Far-right drifting boat facing left
            GuestAnchor {
                x: 140,
                y: 31,
                flip_x: false,
                has_boat: true,
                bobber_x: 108,
                bobber_y: 68,
            },
        ],
        BiomeId::CoralCove => [
            // Slot 0: Left sandy cove bank facing right
            GuestAnchor {
                x: 12,
                y: 14,
                flip_x: true,
                has_boat: false,
                bobber_x: 50,
                bobber_y: 40,
            },
            // Slot 1: Center-left anchored boat facing right
            GuestAnchor {
                x: 48,
                y: 14,
                flip_x: true,
                has_boat: true,
                bobber_x: 82,
                bobber_y: 41,
            },
            // Slot 2: Right coastal ledge beside Host facing left
            GuestAnchor {
                x: 140,
                y: 15,
                flip_x: false,
                has_boat: false,
                bobber_x: 96,
                bobber_y: 40,
            },
        ],
        BiomeId::MapleVale => [
            // Slot 0: Left autumn bank (clearing Stag Deer at x=8..30) facing right
            GuestAnchor {
                x: 34,
                y: 61,
                flip_x: true,
                has_boat: false,
                bobber_x: 64,
                bobber_y: 103,
            },
            // Slot 1: Mid-left amber stream boat facing right
            GuestAnchor {
                x: 56,
                y: 71,
                flip_x: true,
                has_boat: true,
                bobber_x: 82,
                bobber_y: 108,
            },
            // Slot 2: Right maple bank (clearing Red Fox at x=150) facing left
            GuestAnchor {
                x: 130,
                y: 63,
                flip_x: false,
                has_boat: false,
                bobber_x: 104,
                bobber_y: 104,
            },
        ],
        BiomeId::FrostpineValley => [
            // Slot 0: Left snowy bank beside stream (clearing Capybara onsen x=12..40) facing right
            GuestAnchor {
                x: 48,
                y: 66,
                flip_x: true,
                has_boat: false,
                bobber_x: 76,
                bobber_y: 104,
            },
            // Slot 1: Far-right snowbank companion beside Host facing left
            GuestAnchor {
                x: 142,
                y: 68,
                flip_x: false,
                has_boat: false,
                bobber_x: 102,
                bobber_y: 106,
            },
            // Slot 2: Upper-left snowy cedar perch facing right
            GuestAnchor {
                x: 16,
                y: 56,
                flip_x: true,
                has_boat: false,
                bobber_x: 64,
                bobber_y: 100,
            },
        ],
    }
}

#[inline]
fn put_clipped(fb: &mut Framebuffer, x: i32, y: i32, col: [u8; 4], min_y: i32, max_y: i32) {
    if y >= min_y && y < max_y {
        fb.put_pixel(x, y, col);
    }
}

fn fill_rect_clipped(
    fb: &mut Framebuffer,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    col: [u8; 4],
    min_y: i32,
    max_y: i32,
) {
    for dy in 0..h {
        let py = y + dy;
        if py < min_y || py >= max_y {
            continue;
        }
        for dx in 0..w {
            fb.put_pixel(x + dx, py, col);
        }
    }
}

fn stroke_rect_clipped(
    fb: &mut Framebuffer,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    col: [u8; 4],
    min_y: i32,
    max_y: i32,
) {
    if w <= 0 || h <= 0 {
        return;
    }
    fill_rect_clipped(fb, x, y, w, 1, col, min_y, max_y);
    fill_rect_clipped(fb, x, y + h - 1, w, 1, col, min_y, max_y);
    fill_rect_clipped(fb, x, y, 1, h, col, min_y, max_y);
    fill_rect_clipped(fb, x + w - 1, y, 1, h, col, min_y, max_y);
}

fn draw_line_clipped(
    fb: &mut Framebuffer,
    mut x0: i32,
    mut y0: i32,
    x1: i32,
    y1: i32,
    col: [u8; 4],
    min_y: i32,
    max_y: i32,
) {
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    loop {
        put_clipped(fb, x0, y0, col, min_y, max_y);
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

#[allow(clippy::too_many_arguments)]
fn blit_clipped(
    fb: &mut Framebuffer,
    sheet: &SpriteSheet,
    frame_idx: usize,
    dst_x: i32,
    dst_y: i32,
    tod: Option<TimeOfDay>,
    flip_x: bool,
    min_y: i32,
    max_y: i32,
) {
    let fw = sheet.frame_width;
    for fy in 0..sheet.frame_height {
        let py = dst_y + fy as i32;
        if py < min_y || py >= max_y || py < 0 || py >= fb.height as i32 {
            continue;
        }
        for fx in 0..fw {
            let px = dst_x + fx as i32;
            if px < 0 || px >= fb.width as i32 {
                continue;
            }
            let sx = if flip_x { fw - 1 - fx } else { fx };
            let mut col = sheet.pixel_in_frame(frame_idx, sx, fy);
            if col[3] == 0 {
                continue;
            }
            if let Some(t) = tod {
                col = apply_time_tint(col, t);
            }
            fb.put_pixel(px, py, col);
        }
    }
}

fn guest_phase(phase_str: &str) -> FishingPhase {
    match phase_str {
        "BreakCoffee" => FishingPhase::BreakCoffee,
        "Casting" => FishingPhase::Casting,
        "Reeling" => FishingPhase::Reeling,
        "Caught" => FishingPhase::Caught {
            item_id: String::new(),
            sprite_id: String::new(),
            rarity: "Common".to_string(),
            used_star_bait: false,
            grade: 1,
            perfect_hook: false,
            is_new_species: false,
            is_new_record: false,
        },
        _ => FishingPhase::Waiting,
    }
}

fn rod_sprite_for_level<'a>(state: &'a GameState, level: u8) -> &'a str {
    &state.cfg.rod_for_level(level.clamp(1, 5)).sprite_id
}

fn boat_sprite_for_level<'a>(state: &'a GameState, level: u8) -> &'a str {
    &state.cfg.boat_for_level(level.clamp(1, 3)).sprite_id
}

/// Render up to 3 visible Cozy Room guests (`Host + 3 Tamu` = 4 players total!)
/// onto the active biome diorama.
#[allow(clippy::too_many_arguments)]
pub fn render_room_guests(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    state: &GameState,
    biome: BiomeId,
    ox: i32,
    base_y: i32,
    min_y: i32,
    max_y: i32,
    tod: TimeOfDay,
) {
    if !state.mp.in_room() || state.should_hide_mp_guests() {
        return;
    }
    let others = state.mp.visible_other_anglers();
    if others.is_empty() {
        return;
    }

    let anchors = guest_anchors(biome);
    let t = state.anim_time;

    for (idx, guest) in others.iter().take(3).enumerate() {
        let anchor = anchors[idx];
        let phase_offset = (idx as f64) * 1.37;
        let bob = if anchor.has_boat {
            if ((t + phase_offset) * 1.4).sin() > 0.3 {
                1
            } else {
                0
            }
        } else {
            0
        };

        let char_x = ox + anchor.x;
        let char_y = base_y + anchor.y + bob;

        // 1. Optional Boat underneath floating guests
        if anchor.has_boat {
            let boat_sheet = assets.get(boat_sprite_for_level(state, guest.appearance.boat_level));
            let boat_frame = (((t + phase_offset) * 2.0) as usize) % boat_sheet.frames.max(1);
            let boat_x = if anchor.flip_x {
                char_x - 7
            } else {
                char_x - 11
            };
            let boat_y = char_y + 15;
            blit_clipped(
                fb,
                boat_sheet,
                boat_frame,
                boat_x,
                boat_y,
                Some(tod),
                anchor.flip_x,
                min_y,
                max_y,
            );
        }

        // 2. Guest Paper-Doll Angler + Separated Rod Lv.1-5
        let phase = guest_phase(&guest.fishing_phase);
        let (fps, rod_base, rod_behind, tip_local) = match &phase {
            FishingPhase::BreakCoffee => (3.0, 16usize, true, None),
            FishingPhase::Casting => (8.0, 4usize, false, Some((1, 11))),
            FishingPhase::Waiting => {
                let f = (((t + phase_offset) * 4.0) as usize) % 4;
                let tip = if f == 1 || f == 3 { (1, 9) } else { (1, 8) };
                (4.0, 0usize, false, Some(tip))
            }
            FishingPhase::Reeling => {
                let f = (((t + phase_offset) * 8.0) as usize) % 4;
                let tips = [(2, 10), (3, 7), (2, 11), (3, 8)];
                (8.0, 8usize, false, Some(tips[f]))
            }
            FishingPhase::Caught { .. } => (6.0, 12usize, false, None),
        };
        let char_frame = (((t + phase_offset) * fps) as usize) % 4;
        let rod_sheet = assets.get(rod_sprite_for_level(state, guest.appearance.rod_level));
        let rod_frame = rod_base + char_frame;

        if rod_behind {
            blit_clipped(
                fb,
                rod_sheet,
                rod_frame,
                char_x,
                char_y,
                Some(tod),
                anchor.flip_x,
                min_y,
                max_y,
            );
        }

        let angler_app = guest.appearance.to_angler();
        wardrobe_gfx::render_angler_paperdoll_ext(
            fb,
            assets,
            &angler_app,
            &phase,
            char_frame,
            char_x,
            char_y,
            1,
            Some(tod),
            anchor.flip_x,
            min_y,
            max_y,
        );

        if !rod_behind {
            blit_clipped(
                fb,
                rod_sheet,
                rod_frame,
                char_x,
                char_y,
                Some(tod),
                anchor.flip_x,
                min_y,
                max_y,
            );
        }

        // 3. Fishing line + bobber
        if matches!(
            phase,
            FishingPhase::Waiting | FishingPhase::Reeling | FishingPhase::Casting
        ) {
            let bobber_x = ox + anchor.bobber_x;
            let bobber_y = base_y + anchor.bobber_y + if matches!(phase, FishingPhase::Reeling) { 1 } else { 0 };
            if let Some((tx, ty)) = tip_local {
                let line_x0 = if anchor.flip_x {
                    char_x + (31 - tx)
                } else {
                    char_x + tx
                };
                let line_y0 = char_y + ty;
                let line_col = if tod == TimeOfDay::Night {
                    palette::CREAM_PAPER
                } else {
                    palette::DEEP_SLATE
                };
                draw_line_clipped(fb, line_x0, line_y0, bobber_x + 4, bobber_y + 1, line_col, min_y, max_y);
            }
            let bobber_id = if guest.appearance.bobber.is_empty()
                || guest.appearance.bobber == "bobber_classic"
            {
                "prop_bobber"
            } else {
                guest.appearance.bobber.as_str()
            };
            let bobber_sheet = assets.get(bobber_id);
            let bf = (((t + phase_offset) * 3.0) as usize) % bobber_sheet.frames.max(1);
            blit_clipped(
                fb,
                bobber_sheet,
                bf,
                bobber_x,
                bobber_y,
                Some(tod),
                false,
                min_y,
                max_y,
            );
        }

        // 4. Compact Nameplate Pill right under or above guest (shows Focus dot + Nickname)
        render_guest_nameplate(fb, guest, char_x + 16, char_y + 32, ox, min_y, max_y);

        // 5. Guest Catch Celebration Mini-Sprite + Stars (when guest catches a fish!)
        if let Some(catch) = &guest.active_catch {
            render_guest_catch_popup(fb, assets, catch, char_x + 16, char_y - 14, ox, min_y, max_y);
        }

        // 6. Emote Badge & 5s Ephemeral Speech Bubble
        let bubble_anchor_y = char_y - 2;
        if let Some((text, _)) = &guest.active_bubble {
            if !state.save.settings.mp_mute_chat {
                render_speech_bubble(fb, text, char_x + 16, bubble_anchor_y, ox, min_y, max_y);
            }
        } else if let Some((emote_id, _)) = &guest.active_emote {
            render_emote_badge(fb, emote_id, char_x + 16, bubble_anchor_y, ox, min_y, max_y);
        }
    }
}

/// Render the local player's own active ephemeral speech bubble or emote badge above their head.
#[allow(clippy::too_many_arguments)]
pub fn render_local_chat_and_emote(
    fb: &mut Framebuffer,
    state: &GameState,
    local_char_x: i32,
    local_char_y: i32,
    ox: i32,
    min_y: i32,
    max_y: i32,
) {
    if !state.mp.in_room() || state.should_hide_mp_guests() {
        return;
    }
    let cx = local_char_x + 16;
    let by = local_char_y - 2;
    if let Some((text, _)) = &state.mp.local_bubble {
        if !state.save.settings.mp_mute_chat {
            render_speech_bubble(fb, text, cx, by, ox, min_y, max_y);
            return;
        }
    }
    if let Some((emote_id, _)) = &state.mp.local_emote {
        render_emote_badge(fb, emote_id, cx, by, ox, min_y, max_y);
    }
}

fn render_guest_nameplate(
    fb: &mut Framebuffer,
    guest: &GuestAnglerSlot,
    cx: i32,
    y: i32,
    ox: i32,
    min_y: i32,
    max_y: i32,
) {
    let short_nick: String = guest.nickname.chars().take(7).collect();
    if short_nick.is_empty() {
        return;
    }
    let tw = font::measure_text(&short_nick);
    let pw = tw + 9; // 2px pad + 3px status dot + 2px gap + text + 2px pad
    let ph = 10;
    let px = (cx - pw / 2).clamp(ox + 2, ox + 178 - pw);
    let py = y.clamp(min_y + 1, max_y - ph - 1);

    fill_rect_clipped(fb, px, py, pw, ph, palette::CREAM_PAPER, min_y, max_y);
    stroke_rect_clipped(fb, px, py, pw, ph, palette::INK_PLUM, min_y, max_y);
    let dot_col = if guest.is_focusing {
        palette::SAGE_LEAF
    } else {
        palette::AMBER_GOLD
    };
    fill_rect_clipped(fb, px + 2, py + 4, 2, 2, dot_col, min_y, max_y);
    if py + 1 >= min_y && py + 8 < max_y {
        font::draw_text(fb, px + 6, py + 2, &short_nick, palette::INK_PLUM);
    }
}

#[allow(clippy::too_many_arguments)]
fn render_guest_catch_popup(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    catch: &crate::net::room::GuestCatchPopup,
    cx: i32,
    y: i32,
    ox: i32,
    min_y: i32,
    max_y: i32,
) {
    let px = (cx - 12).clamp(ox + 3, ox + 153);
    let py = y.max(min_y + 2);
    fill_rect_clipped(fb, px, py, 24, 15, palette::CREAM_PAPER, min_y, max_y);
    stroke_rect_clipped(fb, px, py, 24, 15, palette::AMBER_GOLD, min_y, max_y);
    let fish_sheet = assets.get(&catch.fish_id);
    blit_clipped(fb, fish_sheet, 0, px + 4, py - 1, None, false, min_y, max_y);
    // Tiny star dots for grade 1..3
    for s in 0..catch.grade.clamp(1, 3) as i32 {
        fill_rect_clipped(
            fb,
            px + 6 + s * 4,
            py + 11,
            2,
            2,
            palette::AMBER_GOLD,
            min_y,
            max_y,
        );
    }
}

fn render_speech_bubble(
    fb: &mut Framebuffer,
    text: &str,
    cx: i32,
    anchor_y: i32,
    ox: i32,
    min_y: i32,
    max_y: i32,
) {
    let clipped: String = text.chars().take(18).collect();
    if clipped.is_empty() {
        return;
    }
    let tw = font::measure_text(&clipped);
    let bw = (tw + 8).min(116);
    let bh = 12;
    let bx = (cx - bw / 2).clamp(ox + 2, ox + 178 - bw);
    let by = (anchor_y - bh - 2).max(min_y + 2);

    fill_rect_clipped(fb, bx, by, bw, bh, palette::CREAM_PAPER, min_y, max_y);
    stroke_rect_clipped(fb, bx, by, bw, bh, palette::INK_PLUM, min_y, max_y);
    // Little pointer triangle
    let tip_x = cx.clamp(bx + 3, bx + bw - 4);
    put_clipped(fb, tip_x, by + bh, palette::INK_PLUM, min_y, max_y);
    put_clipped(fb, tip_x - 1, by + bh - 1, palette::CREAM_PAPER, min_y, max_y);
    put_clipped(fb, tip_x, by + bh - 1, palette::CREAM_PAPER, min_y, max_y);

    if by + 2 >= min_y && by + 9 < max_y {
        font::draw_text(fb, bx + 4, by + 3, &clipped, palette::INK_PLUM);
    }
}

fn render_emote_badge(
    fb: &mut Framebuffer,
    emote_id: &str,
    cx: i32,
    anchor_y: i32,
    ox: i32,
    min_y: i32,
    max_y: i32,
) {
    let bw = 13;
    let bh = 12;
    let bx = (cx - bw / 2).clamp(ox + 2, ox + 178 - bw);
    let by = (anchor_y - bh - 2).max(min_y + 2);

    fill_rect_clipped(fb, bx, by, bw, bh, palette::CREAM_PAPER, min_y, max_y);
    stroke_rect_clipped(fb, bx, by, bw, bh, palette::INK_PLUM, min_y, max_y);
    put_clipped(fb, bx + bw / 2, by + bh, palette::INK_PLUM, min_y, max_y);

    // 6 Cozy Pixel Emotes strictly in Cozy Riverbank 24
    let (pattern, c1, c2): ([&str; 5], [u8; 4], [u8; 4]) = match emote_id {
        "heart" => (
            [".#.#.", "#####", "#####", ".###.", "..#.."],
            palette::CORAL_FISH,
            palette::HONEY_GLOW,
        ),
        "coffee" => (
            [".*.*.", "####.", "#..##", "####.", ".##.."],
            palette::CEDAR_BASE,
            palette::CREAM_PAPER,
        ),
        "fish" => (
            ["..##.", "#.###", "####*", "#.###", "..##."],
            palette::RIVER_MID,
            palette::HONEY_GLOW,
        ),
        "focus" => (
            ["..*..", ".###.", "*###*", ".###.", "..*.."],
            palette::SAGE_LEAF,
            palette::HONEY_GLOW,
        ),
        "sparkle" => (
            ["..#..", "..#..", "##*##", "..#..", "..#.."],
            palette::AMBER_GOLD,
            palette::HONEY_GLOW,
        ),
        _ => (
            // "wave"
            [".*.*.", ".###.", "#####", ".###.", "..#.."],
            palette::PEACH_SKIN,
            palette::AMBER_GOLD,
        ),
    };

    for (dy, row) in pattern.iter().enumerate() {
        for (dx, ch) in row.chars().enumerate() {
            let col = match ch {
                '#' => c1,
                '*' => c2,
                _ => continue,
            };
            put_clipped(fb, bx + 4 + dx as i32, by + 3 + dy as i32, col, min_y, max_y);
        }
    }
}
