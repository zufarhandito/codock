use crate::core::state::TimeOfDay;

#[derive(Debug, Clone)]
pub struct SpriteSheet {
    pub width: u32,
    pub height: u32,
    pub frame_width: u32,
    pub frame_height: u32,
    pub frames: usize,
    #[allow(dead_code)]
    pub fps: u32,
    /// Straight RGBA8 pixels, length = width * height * 4
    pub pixels: Vec<u8>,
}

impl SpriteSheet {
    pub fn placeholder(frame_width: u32, frame_height: u32, frames: usize, fps: u32) -> Self {
        let frames = frames.max(1);
        let width = frame_width * frames as u32;
        let height = frame_height;
        let mut pixels = vec![0u8; (width * height * 4) as usize];
        for y in 0..height {
            for x in 0..width {
                let is_border = x == 0
                    || y == 0
                    || x == width - 1
                    || y == height - 1
                    || (x % frame_width == 0);
                let col = if is_border {
                    [0x24, 0x1F, 0x2B, 255] // Ink Plum
                } else {
                    [0xC7, 0x68, 0x52, 255] // Terracotta fallback
                };
                let idx = ((y * width + x) * 4) as usize;
                pixels[idx..idx + 4].copy_from_slice(&col);
            }
        }
        Self {
            width,
            height,
            frame_width,
            frame_height,
            frames,
            fps,
            pixels,
        }
    }

    #[inline]
    pub fn pixel_in_frame(&self, frame_idx: usize, fx: u32, fy: u32) -> [u8; 4] {
        let f = if self.frames == 0 {
            0
        } else {
            frame_idx % self.frames
        };
        let x = (f as u32) * self.frame_width + fx;
        if x >= self.width || fy >= self.height {
            return [0, 0, 0, 0];
        }
        let idx = ((fy * self.width + x) * 4) as usize;
        [
            self.pixels[idx],
            self.pixels[idx + 1],
            self.pixels[idx + 2],
            self.pixels[idx + 3],
        ]
    }
}

/// Apply real-time Time-of-Day tinting from `codock_mvp_specification.md` Section 4.
/// - Morning (05:00-09:59): Blend 10% #FFF5EB
/// - Day (10:00-15:59): Neutral (100% original palette)
/// - Evening (16:00-18:59): Blend 22% #F2B588
/// - Night (19:00-04:59): Multiply/Blend 45% #5A6B9C
#[inline]
pub fn apply_time_tint(rgba: [u8; 4], tod: TimeOfDay) -> [u8; 4] {
    if rgba[3] == 0 {
        return rgba;
    }
    let (r, g, b) = (rgba[0] as f32, rgba[1] as f32, rgba[2] as f32);
    let (nr, ng, nb) = match tod {
        TimeOfDay::Day => return rgba,
        TimeOfDay::Morning => {
            let f = 0.10f32;
            (
                r * (1.0 - f) + 255.0 * f,
                g * (1.0 - f) + 245.0 * f,
                b * (1.0 - f) + 235.0 * f,
            )
        }
        TimeOfDay::Evening => {
            let f = 0.22f32;
            (
                r * (1.0 - f) + 242.0 * f,
                g * (1.0 - f) + 181.0 * f,
                b * (1.0 - f) + 136.0 * f,
            )
        }
        TimeOfDay::Night => {
            let f = 0.45f32;
            let (tr, tg, tb) = (90.0f32 / 255.0, 107.0f32 / 255.0, 156.0f32 / 255.0);
            (
                r * (1.0 - f) + (r * tr) * f,
                g * (1.0 - f) + (g * tg) * f,
                b * (1.0 - f) + (b * tb) * f,
            )
        }
    };
    [
        nr.round().clamp(0.0, 255.0) as u8,
        ng.round().clamp(0.0, 255.0) as u8,
        nb.round().clamp(0.0, 255.0) as u8,
        rgba[3],
    ]
}
