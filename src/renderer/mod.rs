pub mod account_ui;
pub mod almanac_ui;
pub mod coral_cove;
pub mod font;
pub mod frostpine_valley;
pub mod icons;
pub mod maple_vale;
pub mod multiplayer;
pub mod notch_ui;
pub mod palette;
pub mod scene;
pub mod ui;
pub mod wardrobe;
pub mod world_map;

use crate::assets::sprite::{apply_time_tint, SpriteSheet};
use crate::core::state::TimeOfDay;

#[derive(Debug, Clone)]
pub struct Framebuffer {
    pub width: u32,
    pub height: u32,
    /// Straight RGBA8 pixels, length = width * height * 4
    pub pixels: Vec<u8>,
}

impl Framebuffer {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![0u8; (width * height * 4) as usize],
        }
    }

    pub fn resize_if_needed(&mut self, width: u32, height: u32) {
        if self.width != width || self.height != height {
            self.width = width;
            self.height = height;
            let needed = (width * height * 4) as usize;
            self.pixels.resize(needed, 0);
            // Release peak Expanded capacity when shrinking back to Peek / Smart Notch
            if self.pixels.capacity() > needed.saturating_mul(2) && self.pixels.capacity() > 96 * 1024
            {
                self.pixels.shrink_to_fit();
            }
        }
    }

    pub fn clear(&mut self) {
        self.pixels.fill(0);
    }

    #[inline]
    pub fn put_pixel(&mut self, x: i32, y: i32, rgba: [u8; 4]) {
        if rgba[3] == 0 || x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let idx = (((y as u32) * self.width + (x as u32)) * 4) as usize;
        self.pixels[idx] = rgba[0];
        self.pixels[idx + 1] = rgba[1];
        self.pixels[idx + 2] = rgba[2];
        self.pixels[idx + 3] = 255; // Hard alpha enforcement
    }

    /// SNES color-math style light/tint blend onto ALREADY-OPAQUE diorama pixels only.
    /// Never writes onto transparent sky (`alpha == 0`), strictly preserving hard binary window alpha (`0` or `255`).
    #[inline]
    pub fn blend_opaque_pixel(&mut self, x: i32, y: i32, tint: [u8; 3], alpha: f32) {
        if alpha <= 0.0 || x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let idx = (((y as u32) * self.width + (x as u32)) * 4) as usize;
        if self.pixels[idx + 3] != 255 {
            return;
        }
        let a = alpha.clamp(0.0, 1.0);
        let inv = 1.0 - a;
        self.pixels[idx] = (self.pixels[idx] as f32 * inv + tint[0] as f32 * a).round() as u8;
        self.pixels[idx + 1] = (self.pixels[idx + 1] as f32 * inv + tint[1] as f32 * a).round() as u8;
        self.pixels[idx + 2] = (self.pixels[idx + 2] as f32 * inv + tint[2] as f32 * a).round() as u8;
        self.pixels[idx + 3] = 255;
    }

    #[allow(dead_code)]
    #[inline]
    pub fn alpha_at(&self, lx: i32, ly: i32) -> u8 {
        if lx < 0 || ly < 0 || lx >= self.width as i32 || ly >= self.height as i32 {
            return 0;
        }
        let idx = (((ly as u32) * self.width + (lx as u32)) * 4 + 3) as usize;
        self.pixels[idx]
    }

    /// Hard-alpha pixel-accurate hit-test for selective OS click-through.
    #[allow(dead_code)]
    pub fn hit_test_scaled(&self, screen_x: i32, screen_y: i32, scale: u32) -> bool {
        let s = scale.max(1) as i32;
        if screen_x < 0 || screen_y < 0 {
            return false;
        }
        self.alpha_at(screen_x / s, screen_y / s) == 255
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
        if w <= 0 || h <= 0 || rgba[3] == 0 {
            return;
        }
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = (x + w).min(self.width as i32);
        let y1 = (y + h).min(self.height as i32);
        for py in y0..y1 {
            for px in x0..x1 {
                self.put_pixel(px, py, rgba);
            }
        }
    }

    pub fn stroke_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
        if w <= 0 || h <= 0 {
            return;
        }
        self.fill_rect(x, y, w, 1, rgba);
        self.fill_rect(x, y + h - 1, w, 1, rgba);
        self.fill_rect(x, y, 1, h, rgba);
        self.fill_rect(x + w - 1, y, 1, h, rgba);
    }

    pub fn draw_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, rgba: [u8; 4]) {
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        let mut x = x0;
        let mut y = y0;
        loop {
            self.put_pixel(x, y, rgba);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    pub fn blit_sprite(
        &mut self,
        sheet: &SpriteSheet,
        frame_idx: usize,
        dst_x: i32,
        dst_y: i32,
        tod_tint: Option<TimeOfDay>,
    ) {
        self.blit_sprite_flipped(sheet, frame_idx, dst_x, dst_y, tod_tint, false);
    }

    pub fn blit_sprite_flipped(
        &mut self,
        sheet: &SpriteSheet,
        frame_idx: usize,
        dst_x: i32,
        dst_y: i32,
        tod_tint: Option<TimeOfDay>,
        flip_x: bool,
    ) {
        let fw = sheet.frame_width;
        for fy in 0..sheet.frame_height {
            let py = dst_y + fy as i32;
            if py < 0 || py >= self.height as i32 {
                continue;
            }
            for fx in 0..fw {
                let px = dst_x + fx as i32;
                if px < 0 || px >= self.width as i32 {
                    continue;
                }
                let src_x = if flip_x { fw - 1 - fx } else { fx };
                let mut col = sheet.pixel_in_frame(frame_idx, src_x, fy);
                if col[3] == 0 {
                    continue;
                }
                if let Some(tod) = tod_tint {
                    col = apply_time_tint(col, tod);
                }
                self.put_pixel(px, py, col);
            }
        }
    }

    pub fn blit_sprite_silhouette(
        &mut self,
        sheet: &SpriteSheet,
        frame_idx: usize,
        dst_x: i32,
        dst_y: i32,
        silhouette_color: [u8; 4],
    ) {
        for fy in 0..sheet.frame_height {
            for fx in 0..sheet.frame_width {
                let col = sheet.pixel_in_frame(frame_idx, fx, fy);
                if col[3] != 0 {
                    self.put_pixel(dst_x + fx as i32, dst_y + fy as i32, silhouette_color);
                }
            }
        }
    }

    /// Nearest-neighbor 2x sprite blit for RPG Inspector & Tackle Bench previews.
    /// Strictly preserves hard binary alpha (`0` or `255`).
    pub fn blit_sprite_2x(
        &mut self,
        sheet: &SpriteSheet,
        frame_idx: usize,
        dst_x: i32,
        dst_y: i32,
        tint: Option<TimeOfDay>,
    ) {
        for fy in 0..sheet.frame_height {
            let py = dst_y + (fy as i32) * 2;
            for fx in 0..sheet.frame_width {
                let mut col = sheet.pixel_in_frame(frame_idx, fx, fy);
                if col[3] == 0 {
                    continue;
                }
                if let Some(tod) = tint {
                    col = apply_time_tint(col, tod);
                }
                let px = dst_x + (fx as i32) * 2;
                self.put_pixel(px, py, col);
                self.put_pixel(px + 1, py, col);
                self.put_pixel(px, py + 1, col);
                self.put_pixel(px + 1, py + 1, col);
            }
        }
    }

    /// Blit a distant scenery sprite with smooth vertical aerial-perspective haze
    /// (used for far mountains & back pines in `WeatherKind::Misty`).
    /// Strictly preserves hard binary alpha (`255`).
    pub fn blit_sprite_aerial_haze(
        &mut self,
        sheet: &SpriteSheet,
        frame_idx: usize,
        dst_x: i32,
        dst_y: i32,
        tod: TimeOfDay,
        strength: f32,
    ) {
        let (fog_rgb, base_alpha, max_alpha) = match tod {
            TimeOfDay::Morning => ([0xBCu8, 0xDB, 0xDF], 0.52f32, 0.78f32),
            TimeOfDay::Day => ([0xB2u8, 0xD8, 0xE2], 0.54f32, 0.78f32),
            TimeOfDay::Evening => ([0xA6u8, 0xB4, 0xC6], 0.50f32, 0.74f32),
            TimeOfDay::Night => ([0x4Cu8, 0x74, 0x91], 0.48f32, 0.72f32),
        };
        let fh = sheet.frame_height;
        let denom = (fh.saturating_sub(1)).max(1) as f32;
        for fy in 0..fh {
            let py = dst_y + fy as i32;
            if py < 0 || py >= self.height as i32 {
                continue;
            }
            let v_grad = 0.55 + 0.45 * (fy as f32 / denom);
            let a = (base_alpha * strength * v_grad).min(max_alpha);
            let inv = 1.0 - a;
            for fx in 0..sheet.frame_width {
                let px = dst_x + fx as i32;
                if px < 0 || px >= self.width as i32 {
                    continue;
                }
                let mut col = sheet.pixel_in_frame(frame_idx, fx, fy);
                if col[3] == 0 {
                    continue;
                }
                col = apply_time_tint(col, tod);
                let nr = (col[0] as f32 * inv + fog_rgb[0] as f32 * a).round() as u8;
                let ng = (col[1] as f32 * inv + fog_rgb[1] as f32 * a).round() as u8;
                let nb = (col[2] as f32 * inv + fog_rgb[2] as f32 * a).round() as u8;
                self.put_pixel(px, py, [nr, ng, nb, 255]);
            }
        }
    }

    /// Composite a reusable 4-tier density-encoded pixel-art mist sprite (`fx_mist_*`)
    /// smoothly onto opaque diorama pixels (SNES color-math style) while keeping window
    /// alpha strictly binary (`0` or `255`) for crisp organic edges & Windows click-through.
    #[allow(clippy::too_many_arguments)]
    pub fn blit_mist_translucent(
        &mut self,
        sheet: &SpriteSheet,
        frame_idx: usize,
        dst_x: i32,
        dst_y: i32,
        opacity_scale: f32,
        tod: TimeOfDay,
        flip_x: bool,
        allow_valley_fill: bool,
        diorama_ox: i32,
        diorama_oy: i32,
    ) {
        self.blit_mist_translucent_clamped(
            sheet,
            frame_idx,
            dst_x,
            dst_y,
            opacity_scale,
            tod,
            flip_x,
            allow_valley_fill,
            diorama_ox,
            diorama_oy,
            i32::MAX,
        );
    }

    /// Same as `blit_mist_translucent`, but strictly clips all mist pixels to `local_y <= max_local_y`
    /// (e.g., keeping Coral Cove coastal sea-mist cleanly above the ocean waterline `y = 43`
    /// so zero atmospheric fog enters the underwater coral reef!).
    #[allow(clippy::too_many_arguments)]
    pub fn blit_mist_translucent_clamped(
        &mut self,
        sheet: &SpriteSheet,
        frame_idx: usize,
        dst_x: i32,
        dst_y: i32,
        opacity_scale: f32,
        tod: TimeOfDay,
        flip_x: bool,
        allow_valley_fill: bool,
        diorama_ox: i32,
        diorama_oy: i32,
        max_local_y: i32,
    ) {
        let fw = sheet.frame_width;
        let fh = sheet.frame_height;
        for fy in 0..fh {
            let py = dst_y + fy as i32;
            if py < 0 || py >= self.height as i32 {
                continue;
            }
            let local_y = py - diorama_oy;
            if local_y > max_local_y {
                continue;
            }
            for fx in 0..fw {
                let px = dst_x + fx as i32;
                if px < 0 || px >= self.width as i32 {
                    continue;
                }
                let src_x = if flip_x { fw - 1 - fx } else { fx };
                let sc = sheet.pixel_in_frame(frame_idx, src_x, fy);
                if sc[3] == 0 {
                    continue;
                }

                // Decode 4 density tiers from the strict Cozy Riverbank 24 reusable mist asset
                let (density, fog_rgb) = mist_tier_for_pixel(sc, tod);
                let a = (density * opacity_scale).min(0.86);

                let idx = ((py as u32 * self.width + px as u32) * 4) as usize;
                let dst_a = self.pixels[idx + 3];
                if dst_a == 0 {
                    // Only bridge the inner rocky valley / horizon sea pocket with opaque mist core
                    let local_x = px - diorama_ox;
                    if allow_valley_fill
                        && density >= 0.44
                        && local_y >= 34
                        && (22..=156).contains(&local_x)
                    {
                        self.pixels[idx] = fog_rgb[0];
                        self.pixels[idx + 1] = fog_rgb[1];
                        self.pixels[idx + 2] = fog_rgb[2];
                        self.pixels[idx + 3] = 255;
                    }
                    continue;
                }

                let inv = 1.0 - a;
                self.pixels[idx] =
                    (self.pixels[idx] as f32 * inv + fog_rgb[0] as f32 * a).round() as u8;
                self.pixels[idx + 1] =
                    (self.pixels[idx + 1] as f32 * inv + fog_rgb[1] as f32 * a).round() as u8;
                self.pixels[idx + 2] =
                    (self.pixels[idx + 2] as f32 * inv + fog_rgb[2] as f32 * a).round() as u8;
                self.pixels[idx + 3] = 255;
            }
        }
    }

    /// Blit a raw straight-RGBA8 pixel block (e.g., 24x24 Cozy Riverbank 24 avatar).
    pub fn blit_rgba_block(&mut self, dst_x: i32, dst_y: i32, w: u32, h: u32, rgba: &[u8]) {
        if rgba.len() < (w * h * 4) as usize {
            return;
        }
        for fy in 0..h {
            for fx in 0..w {
                let si = ((fy * w + fx) * 4) as usize;
                let col = [rgba[si], rgba[si + 1], rgba[si + 2], rgba[si + 3]];
                self.put_pixel(dst_x + fx as i32, dst_y + fy as i32, col);
            }
        }
    }

    /// Render a 24x24 3x3 (8x8 tile) 9-slice wooden panel cleanly at arbitrary `(w, h)`.
    pub fn blit_9slice(&mut self, sheet: &SpriteSheet, x: i32, y: i32, w: i32, h: i32) {
        if w < 16 || h < 16 || sheet.frame_width < 24 || sheet.frame_height < 24 {
            self.fill_rect(x, y, w, h, palette::CREAM_PAPER);
            self.stroke_rect(x, y, w, h, palette::INK_PLUM);
            return;
        }
        let tile = 8i32;
        for py in 0..h {
            let sy = if py < tile {
                py as u32
            } else if py >= h - tile {
                (24 - (h - py)) as u32
            } else {
                8 + ((py - tile) % 8) as u32
            };
            for px in 0..w {
                let sx = if px < tile {
                    px as u32
                } else if px >= w - tile {
                    (24 - (w - px)) as u32
                } else {
                    8 + ((px - tile) % 8) as u32
                };
                let col = sheet.pixel_in_frame(0, sx, sy);
                if col[3] != 0 {
                    self.put_pixel(x + px, y + py, col);
                }
            }
        }
    }

    /// Nearest-neighbor integer scaling directly into a top-down premultiplied BGRA32 slice
    /// (zero-copy directly into Win32 `CreateDIBSection` bits for `UpdateLayeredWindow`).
    pub fn scale_to_bgra_premul(&self, scale: u32, dst: &mut [u8]) {
        let s = scale.max(1) as usize;
        let out_w = (self.width as usize) * s;
        let out_h = (self.height as usize) * s;
        let needed = out_w * out_h * 4;
        if dst.len() != needed {
            return;
        }

        let lw = self.width as usize;
        let lh = self.height as usize;

        for ly in 0..lh {
            let src_row_off = ly * lw * 4;
            let first_out_row_off = (ly * s) * out_w * 4;
            // Build one scaled horizontal scanline
            for lx in 0..lw {
                let si = src_row_off + lx * 4;
                let a = self.pixels[si + 3];
                let (b, g, r) = if a == 0 {
                    (0, 0, 0)
                } else {
                    (self.pixels[si + 2], self.pixels[si + 1], self.pixels[si])
                };
                let base_di = first_out_row_off + (lx * s) * 4;
                for rep in 0..s {
                    let di = base_di + rep * 4;
                    dst[di] = b;
                    dst[di + 1] = g;
                    dst[di + 2] = r;
                    dst[di + 3] = a;
                }
            }
            // Duplicate the scaled scanline (s - 1) times vertically via fast memcpy
            let row_bytes = out_w * 4;
            for rep_y in 1..s {
                let dst_off = first_out_row_off + rep_y * row_bytes;
                dst.copy_within(first_out_row_off..first_out_row_off + row_bytes, dst_off);
            }
        }
    }
}

/// Decode 4 smooth atmospheric density tiers from a strict Cozy Riverbank 24 mist sprite pixel.
#[inline]
fn mist_tier_for_pixel(sc: [u8; 4], tod: TimeOfDay) -> (f32, [u8; 3]) {
    let tier = if sc == palette::CREAM_PAPER {
        3
    } else if sc == palette::WATER_FOAM {
        2
    } else if sc == palette::RIVER_SHALLOW {
        1
    } else {
        0 // palette::DENIM_COZY or fallback outer veil
    };

    match tod {
        TimeOfDay::Morning => match tier {
            0 => (0.24, [0x94, 0xC4, 0xD0]),
            1 => (0.46, [0xBA, 0xDC, 0xE1]),
            2 => (0.68, [0xD6, 0xEA, 0xEB]),
            _ => (0.80, [0xEF, 0xEC, 0xE2]),
        },
        TimeOfDay::Day => match tier {
            0 => (0.24, [0x8A, 0xBE, 0xCC]),
            1 => (0.46, [0xB0, 0xD7, 0xDF]),
            2 => (0.68, [0xCE, 0xE6, 0xEA]),
            _ => (0.80, [0xE6, 0xEC, 0xE4]),
        },
        TimeOfDay::Evening => match tier {
            0 => (0.24, [0x7D, 0x8B, 0xA6]),
            1 => (0.45, [0x9A, 0xA7, 0xBE]),
            2 => (0.66, [0xBB, 0xC4, 0xD3]),
            _ => (0.78, [0xD8, 0xD6, 0xDA]),
        },
        TimeOfDay::Night => match tier {
            0 => (0.24, [0x3D, 0x5E, 0x7A]),
            1 => (0.44, [0x53, 0x80, 0x99]),
            2 => (0.64, [0x72, 0xA6, 0xBA]),
            _ => (0.76, [0x9C, 0xC6, 0xD2]),
        },
    }
}

