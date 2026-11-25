pub mod sprite;

use serde::Deserialize;
use sprite::SpriteSheet;
use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
pub struct SpriteMeta {
    pub path: String,
    pub frame_width: u32,
    pub frame_height: u32,
    pub frames: usize,
    pub fps: u32,
    #[serde(default)]
    pub category: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
pub struct AssetsManifest {
    pub version: u32,
    pub sprites: HashMap<String, SpriteMeta>,
}

pub struct AssetBank {
    pub sprites: HashMap<String, SpriteSheet>,
    #[allow(dead_code)]
    pub fallback_count: usize,
    fallback_default: SpriteSheet,
}

impl AssetBank {
    pub fn load_from_root(project_root: &Path) -> Self {
        let assets_dir = project_root.join("assets");
        let manifest_path = assets_dir.join("assets_manifest.json");
        let mut sprites = HashMap::new();
        let mut fallback_count = 0usize;

        if let Ok(raw) = std::fs::read_to_string(&manifest_path) {
            if let Ok(manifest) = serde_json::from_str::<AssetsManifest>(&raw) {
                for (id, meta) in manifest.sprites {
                    let full_path = assets_dir.join(&meta.path);
                    match decode_png_rgba(&full_path) {
                        Ok((w, h, pixels))
                            if w == meta.frame_width * meta.frames as u32
                                && h == meta.frame_height =>
                        {
                            sprites.insert(
                                id,
                                SpriteSheet {
                                    width: w,
                                    height: h,
                                    frame_width: meta.frame_width,
                                    frame_height: meta.frame_height,
                                    frames: meta.frames.max(1),
                                    fps: meta.fps,
                                    pixels,
                                },
                            );
                        }
                        _ => {
                            fallback_count += 1;
                            sprites.insert(
                                id,
                                SpriteSheet::placeholder(
                                    meta.frame_width.max(4),
                                    meta.frame_height.max(4),
                                    meta.frames.max(1),
                                    meta.fps,
                                ),
                            );
                        }
                    }
                }
            }
        }

        Self {
            sprites,
            fallback_count,
            fallback_default: SpriteSheet::placeholder(16, 16, 1, 0),
        }
    }

    pub fn get(&self, id: &str) -> &SpriteSheet {
        self.sprites.get(id).unwrap_or(&self.fallback_default)
    }
}

pub fn decode_png_rgba(path: &Path) -> Result<(u32, u32, Vec<u8>), String> {
    let file = File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let mut decoder = png::Decoder::new(BufReader::new(file));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
    let mut reader = decoder
        .read_info()
        .map_err(|e| format!("read_info {}: {e}", path.display()))?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader
        .next_frame(&mut buf)
        .map_err(|e| format!("decode frame {}: {e}", path.display()))?;
    let bytes = &buf[..info.buffer_size()];

    let rgba = match info.color_type {
        png::ColorType::Rgba => bytes.to_vec(),
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for chunk in bytes.chunks_exact(3) {
                out.extend_from_slice(&[chunk[0], chunk[1], chunk[2], 255]);
            }
            out
        }
        png::ColorType::GrayscaleAlpha => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for chunk in bytes.chunks_exact(2) {
                out.extend_from_slice(&[chunk[0], chunk[0], chunk[0], chunk[1]]);
            }
            out
        }
        png::ColorType::Grayscale => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for &g in bytes {
                out.extend_from_slice(&[g, g, g, 255]);
            }
            out
        }
        other => return Err(format!("unsupported color type {:?}", other)),
    };

    Ok((info.width, info.height, rgba))
}
