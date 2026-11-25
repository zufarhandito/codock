//! Google OIDC UserInfo fetch + 24x24 nearest-neighbor Cozy Riverbank 24 avatar pixelizer.

use crate::renderer::palette;
use serde::Deserialize;
use std::io::{Cursor, Read};
use std::path::Path;
use std::time::Duration;

pub const AVATAR_SIZE: u32 = 24;

/// Exact 24 solid colors from `Cozy Riverbank 24` (zero pure `#000000`, hard alpha `255`).
pub const COZY_RIVERBANK_24: [[u8; 4]; 24] = [
    palette::INK_PLUM,
    palette::DEEP_SLATE,
    palette::MUTED_STONE,
    palette::BARK_DARK,
    palette::CEDAR_BASE,
    palette::OAK_WARM,
    palette::SAND_HIGHLIGHT,
    palette::MOSS_SHADOW,
    palette::PINE_BASE,
    palette::SAGE_LEAF,
    palette::SPROUT_TIP,
    palette::RIVER_DEEP,
    palette::RIVER_MID,
    palette::RIVER_SHALLOW,
    palette::WATER_FOAM,
    palette::CREAM_PAPER,
    palette::PARCHMENT_MID,
    palette::PEACH_SKIN,
    palette::TERRACOTTA,
    palette::DENIM_COZY,
    palette::CORAL_FISH,
    palette::AMBER_GOLD,
    palette::HONEY_GLOW,
    palette::SOFT_BERRY,
];

#[derive(Debug, Clone, Deserialize)]
pub struct GoogleUserInfo {
    pub sub: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub picture: Option<String>,
}

pub fn fetch_userinfo(access_token: &str) -> Result<GoogleUserInfo, String> {
    let resp = ureq::get("https://openidconnect.googleapis.com/v1/userinfo")
        .set("Authorization", &format!("Bearer {access_token}"))
        .timeout(Duration::from_secs(12))
        .call()
        .map_err(|e| format!("UserInfo fetch failed: {e}"))?;

    let mut info: GoogleUserInfo = resp
        .into_json()
        .map_err(|e| format!("Invalid UserInfo JSON: {e}"))?;
    if info.name.trim().is_empty() {
        info.name = info
            .email
            .split('@')
            .next()
            .unwrap_or("Angler")
            .to_string();
    }
    Ok(info)
}

/// Find the closest perceptual color in `Cozy Riverbank 24` using weighted RGB distance.
pub fn quantize_to_cozy_palette(r: u8, g: u8, b: u8) -> [u8; 4] {
    let mut best = COZY_RIVERBANK_24[0];
    let mut best_dist = u64::MAX;
    let r = r as i64;
    let g = g as i64;
    let b = b as i64;

    for col in COZY_RIVERBANK_24 {
        let dr = r - col[0] as i64;
        let dg = g - col[1] as i64;
        let db = b - col[2] as i64;
        // Weighted perceptual RGB distance (green carries highest luminance sensitivity)
        let dist = (2 * dr * dr + 4 * dg * dg + 3 * db * db) as u64;
        if dist < best_dist {
            best_dist = dist;
            best = col;
        }
    }
    best
}

/// Downscale arbitrary RGBA8 image via nearest-neighbor to `24x24`, quantize every pixel
/// strictly to `Cozy Riverbank 24`, and draw a crisp 1px `Ink Plum` (`#241F2B`) border.
pub fn pixelize_rgba_to_24x24(src_w: u32, src_h: u32, src_rgba: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; (AVATAR_SIZE * AVATAR_SIZE * 4) as usize];
    if src_w == 0 || src_h == 0 || src_rgba.len() < (src_w * src_h * 4) as usize {
        return generate_mock_angler_avatar_24x24();
    }

    // Center-crop to square so portrait/landscape photos don't stretch
    let side = src_w.min(src_h);
    let crop_x = (src_w - side) / 2;
    let crop_y = (src_h - side) / 2;

    for y in 0..AVATAR_SIZE {
        for x in 0..AVATAR_SIZE {
            let di = ((y * AVATAR_SIZE + x) * 4) as usize;
            if x == 0 || y == 0 || x == AVATAR_SIZE - 1 || y == AVATAR_SIZE - 1 {
                out[di..di + 4].copy_from_slice(&palette::INK_PLUM);
                continue;
            }
            let sx = crop_x + ((x * side) / AVATAR_SIZE).min(side - 1);
            let sy = crop_y + ((y * side) / AVATAR_SIZE).min(side - 1);
            let si = ((sy * src_w + sx) * 4) as usize;
            let a = src_rgba[si + 3];
            let col = if a < 128 {
                palette::PARCHMENT_MID
            } else {
                quantize_to_cozy_palette(src_rgba[si], src_rgba[si + 1], src_rgba[si + 2])
            };
            out[di..di + 4].copy_from_slice(&col);
        }
    }
    out
}

/// Decode PNG or JPEG bytes to straight RGBA8 `(width, height, pixels)`.
pub fn decode_image_bytes(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    // Detect PNG signature `\x89PNG\r\n\x1a\n`
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        let mut decoder = png::Decoder::new(Cursor::new(bytes));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder
            .read_info()
            .map_err(|e| format!("PNG decode failed: {e}"))?;
        let mut buf = vec![0u8; reader.output_buffer_size()];
        let info = reader
            .next_frame(&mut buf)
            .map_err(|e| format!("PNG frame failed: {e}"))?;
        let raw = &buf[..info.buffer_size()];
        let w = info.width;
        let h = info.height;
        let mut rgba = Vec::with_capacity((w * h * 4) as usize);
        match info.color_type {
            png::ColorType::Rgba => rgba.extend_from_slice(raw),
            png::ColorType::Rgb => {
                for px in raw.chunks_exact(3) {
                    rgba.extend_from_slice(&[px[0], px[1], px[2], 255]);
                }
            }
            png::ColorType::GrayscaleAlpha => {
                for px in raw.chunks_exact(2) {
                    rgba.extend_from_slice(&[px[0], px[0], px[0], px[1]]);
                }
            }
            png::ColorType::Grayscale => {
                for &g in raw {
                    rgba.extend_from_slice(&[g, g, g, 255]);
                }
            }
            other => return Err(format!("Unsupported PNG color type: {other:?}")),
        }
        return Ok((w, h, rgba));
    }

    // Fallback: JPEG decode via pure-Rust `jpeg-decoder`
    let mut jdec = jpeg_decoder::Decoder::new(Cursor::new(bytes));
    let pixels = jdec
        .decode()
        .map_err(|e| format!("JPEG decode failed: {e}"))?;
    let info = jdec
        .info()
        .ok_or_else(|| "JPEG metadata missing".to_string())?;
    let w = info.width as u32;
    let h = info.height as u32;
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    match info.pixel_format {
        jpeg_decoder::PixelFormat::RGB24 => {
            for px in pixels.chunks_exact(3) {
                rgba.extend_from_slice(&[px[0], px[1], px[2], 255]);
            }
        }
        jpeg_decoder::PixelFormat::L8 => {
            for &g in &pixels {
                rgba.extend_from_slice(&[g, g, g, 255]);
            }
        }
        jpeg_decoder::PixelFormat::CMYK32 => {
            for px in pixels.chunks_exact(4) {
                let c = px[0] as f32 / 255.0;
                let m = px[1] as f32 / 255.0;
                let y = px[2] as f32 / 255.0;
                let k = px[3] as f32 / 255.0;
                let r = (255.0 * (1.0 - c) * (1.0 - k)).clamp(0.0, 255.0) as u8;
                let g = (255.0 * (1.0 - m) * (1.0 - k)).clamp(0.0, 255.0) as u8;
                let b = (255.0 * (1.0 - y) * (1.0 - k)).clamp(0.0, 255.0) as u8;
                rgba.extend_from_slice(&[r, g, b, 255]);
            }
        }
        other => return Err(format!("Unsupported JPEG pixel format: {other:?}")),
    }
    Ok((w, h, rgba))
}

/// Download Google avatar URL once, pixelize to 24x24 Cozy Riverbank 24, and persist lossless PNG.
pub fn download_and_pixelize_avatar(url: &str, dst_png: &Path) -> Result<Vec<u8>, String> {
    let resp = ureq::get(url)
        .timeout(Duration::from_secs(12))
        .call()
        .map_err(|e| format!("Avatar download failed: {e}"))?;
    let mut bytes = Vec::with_capacity(32 * 1024);
    resp.into_reader()
        .take(2 * 1024 * 1024) // hard 2 MB safety cap
        .read_to_end(&mut bytes)
        .map_err(|e| format!("Avatar read failed: {e}"))?;

    let (w, h, rgba) = decode_image_bytes(&bytes)?;
    let pixelized = pixelize_rgba_to_24x24(w, h, &rgba);
    save_avatar_png(dst_png, &pixelized)?;
    Ok(pixelized)
}

pub fn save_avatar_png(path: &Path, rgba_24x24: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("avatar dir failed: {e}"))?;
    }
    let file = std::fs::File::create(path).map_err(|e| format!("avatar create failed: {e}"))?;
    let w = std::io::BufWriter::new(file);
    let mut encoder = png::Encoder::new(w, AVATAR_SIZE, AVATAR_SIZE);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder
        .write_header()
        .map_err(|e| format!("avatar header failed: {e}"))?;
    writer
        .write_image_data(rgba_24x24)
        .map_err(|e| format!("avatar write failed: {e}"))
}

pub fn load_cached_avatar_png(path: &Path) -> Option<Vec<u8>> {
    let bytes = std::fs::read(path).ok()?;
    let (w, h, rgba) = decode_image_bytes(&bytes).ok()?;
    if w == AVATAR_SIZE && h == AVATAR_SIZE && rgba.len() == (AVATAR_SIZE * AVATAR_SIZE * 4) as usize
    {
        Some(rgba)
    } else {
        Some(pixelize_rgba_to_24x24(w, h, &rgba))
    }
}

/// Crisp hand-crafted 24x24 Cozy Riverbank 24 angler portrait for `--mock-google` & fallback.
pub fn generate_mock_angler_avatar_24x24() -> Vec<u8> {
    let mut px = vec![0u8; (AVATAR_SIZE * AVATAR_SIZE * 4) as usize];
    let mut put = |x: u32, y: u32, col: [u8; 4]| {
        if x < AVATAR_SIZE && y < AVATAR_SIZE {
            let i = ((y * AVATAR_SIZE + x) * 4) as usize;
            px[i..i + 4].copy_from_slice(&col);
        }
    };

    // Sky/river cozy backdrop
    for y in 0..AVATAR_SIZE {
        for x in 0..AVATAR_SIZE {
            let bg = if y < 14 {
                palette::RIVER_SHALLOW
            } else if y < 18 {
                palette::RIVER_MID
            } else {
                palette::RIVER_DEEP
            };
            put(x, y, bg);
        }
    }

    // Warm sun glow top-left
    for y in 3..7 {
        for x in 3..7 {
            put(x, y, palette::HONEY_GLOW);
        }
    }

    // Straw fishing hat
    for x in 6..18 {
        put(x, 6, palette::SAND_HIGHLIGHT);
        put(x, 7, palette::AMBER_GOLD);
    }
    for x in 4..20 {
        put(x, 8, palette::OAK_WARM);
        put(x, 9, palette::INK_PLUM);
    }
    for x in 8..16 {
        put(x, 5, palette::SAND_HIGHLIGHT);
    }
    // Hat band
    for x in 6..18 {
        put(x, 7, palette::TERRACOTTA);
    }

    // Angler face
    for y in 10..16 {
        for x in 8..16 {
            put(x, y, palette::PEACH_SKIN);
        }
    }
    // Eyes & cozy blush
    put(10, 12, palette::INK_PLUM);
    put(14, 12, palette::INK_PLUM);
    put(9, 13, palette::CORAL_FISH);
    put(15, 13, palette::CORAL_FISH);
    // Warm smile
    put(11, 14, palette::BARK_DARK);
    put(12, 14, palette::BARK_DARK);
    put(13, 14, palette::BARK_DARK);

    // Cozy denim jacket & scarf
    for y in 16..23 {
        for x in 6..18 {
            put(x, y, palette::DENIM_COZY);
        }
    }
    for x in 8..16 {
        put(x, 16, palette::TERRACOTTA);
        put(x, 17, palette::CORAL_FISH);
    }
    // Coat lapels
    for y in 18..23 {
        put(11, y, palette::CREAM_PAPER);
        put(12, y, palette::CREAM_PAPER);
    }

    // Crisp 1px Ink Plum frame
    for i in 0..AVATAR_SIZE {
        put(i, 0, palette::INK_PLUM);
        put(i, AVATAR_SIZE - 1, palette::INK_PLUM);
        put(0, i, palette::INK_PLUM);
        put(AVATAR_SIZE - 1, i, palette::INK_PLUM);
    }

    px
}

/// Mask email for Meeting Stealth / Privacy mode: `"angler@gmail.com"` -> `"a***@gmail.com"`.
pub fn mask_email(email: &str) -> String {
    let Some((local, domain)) = email.split_once('@') else {
        return "***".to_string();
    };
    let first = local.chars().next().unwrap_or('*');
    format!("{first}***@{domain}")
}
