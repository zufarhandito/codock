pub mod account_ui;
pub mod almanac_ui;
pub mod font;
pub mod palette;
pub mod scene;
pub mod ui;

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
            self.pixels.resize((width * height * 4) as usize, 0);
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

    /// Nearest-neighbor integer scaling into top-down premultiplied BGRA32 bytes for Win32 UpdateLayeredWindow.
    pub fn scale_to_bgra_premul(&self, scale: u32, dst: &mut Vec<u8>) {
        let s = scale.max(1) as usize;
        let out_w = (self.width as usize) * s;
        let out_h = (self.height as usize) * s;
        let needed = out_w * out_h * 4;
        if dst.len() != needed {
            dst.resize(needed, 0);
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
