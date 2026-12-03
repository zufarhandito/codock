//! Feature 16 — Pure-Rust Modular Paper-Doll Angler Compositor & 16x16 Garment Icon Renderer.
//! Strictly adheres to `Cozy Riverbank 24` palette, zero `#000000`, and 100% hard binary alpha (`0`/`255`).
//! Stack-allocated 32x32 pixel buffer (zero heap allocations per frame!).

use crate::assets::sprite::apply_time_tint;
use crate::assets::AssetBank;
use crate::core::fishing::FishingPhase;
use crate::core::state::TimeOfDay;
use crate::core::wardrobe::AnglerAppearance;
use crate::renderer::{palette, Framebuffer};

const TRANSPARENT: [u8; 4] = [0, 0, 0, 0];

struct MiniCanvas<const W: usize, const H: usize> {
    pixels: [[u8; 4]; 1024], // max 32*32 = 1024 on stack
}

impl<const W: usize, const H: usize> MiniCanvas<W, H> {
    fn new() -> Self {
        debug_assert!(W * H <= 1024);
        Self {
            pixels: [TRANSPARENT; 1024],
        }
    }

    #[inline]
    fn put(&mut self, x: i32, y: i32, col: [u8; 4]) {
        if col[3] == 0 || x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
            return;
        }
        self.pixels[(y as usize) * W + (x as usize)] = [col[0], col[1], col[2], 255];
    }

    #[inline]
    fn get(&self, x: i32, y: i32) -> [u8; 4] {
        if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
            return TRANSPARENT;
        }
        self.pixels[(y as usize) * W + (x as usize)]
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, col: [u8; 4]) {
        for dy in 0..h {
            for dx in 0..w {
                self.put(x + dx, y + dy, col);
            }
        }
    }

    fn hline(&mut self, x: i32, y: i32, w: i32, col: [u8; 4]) {
        for dx in 0..w {
            self.put(x + dx, y, col);
        }
    }

    /// Adds a 1px crisp 4-neighbor outline (strictly `Ink Plum` by default).
    fn apply_outline(&mut self, outline_col: [u8; 4]) {
        let mut to_outline = [false; 1024];
        for y in 0..H as i32 {
            for x in 0..W as i32 {
                if self.get(x, y)[3] != 0 {
                    continue;
                }
                if self.get(x - 1, y)[3] != 0
                    || self.get(x + 1, y)[3] != 0
                    || self.get(x, y - 1)[3] != 0
                    || self.get(x, y + 1)[3] != 0
                {
                    to_outline[(y as usize) * W + (x as usize)] = true;
                }
            }
        }
        for i in 0..(W * H) {
            if to_outline[i] {
                self.pixels[i] = [outline_col[0], outline_col[1], outline_col[2], 255];
            }
        }
    }

    fn blit_to_fb(
        &self,
        fb: &mut Framebuffer,
        dst_x: i32,
        dst_y: i32,
        scale: i32,
        tod: Option<TimeOfDay>,
    ) {
        self.blit_to_fb_ext(fb, dst_x, dst_y, scale, tod, false, i32::MIN, i32::MAX);
    }

    #[allow(clippy::too_many_arguments)]
    fn blit_to_fb_ext(
        &self,
        fb: &mut Framebuffer,
        dst_x: i32,
        dst_y: i32,
        scale: i32,
        tod: Option<TimeOfDay>,
        flip_x: bool,
        min_y: i32,
        max_y: i32,
    ) {
        let s = scale.max(1);
        for y in 0..H as i32 {
            for x in 0..W as i32 {
                let src_x = if flip_x { (W as i32) - 1 - x } else { x };
                let mut col = self.pixels[(y as usize) * W + (src_x as usize)];
                if col[3] == 0 {
                    continue;
                }
                if let Some(t) = tod {
                    col = apply_time_tint(col, t);
                }
                let py = dst_y + y * s;
                if s == 1 {
                    if py >= min_y && py < max_y {
                        fb.put_pixel(dst_x + x, py, col);
                    }
                } else {
                    for dy in 0..s {
                        if py + dy >= min_y && py + dy < max_y {
                            fb.fill_rect(dst_x + x * s, py + dy, s, 1, col);
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
struct SkinColors {
    base: [u8; 4],
    shade: [u8; 4],
    blush: [u8; 4],
}

fn skin_palette(id: &str) -> SkinColors {
    match id {
        "skin_cream" => SkinColors {
            base: palette::CREAM_PAPER,
            shade: palette::PEACH_SKIN,
            blush: palette::CORAL_FISH,
        },
        "skin_sand" => SkinColors {
            base: palette::SAND_HIGHLIGHT,
            shade: palette::OAK_WARM,
            blush: palette::TERRACOTTA,
        },
        "skin_oak" => SkinColors {
            base: palette::OAK_WARM,
            shade: palette::CEDAR_BASE,
            blush: palette::TERRACOTTA,
        },
        "skin_cedar" => SkinColors {
            base: palette::CEDAR_BASE,
            shade: palette::BARK_DARK,
            blush: palette::SOFT_BERRY,
        },
        _ => SkinColors {
            base: palette::PEACH_SKIN,
            shade: palette::SAND_HIGHLIGHT,
            blush: palette::CORAL_FISH,
        },
    }
}

#[derive(Clone, Copy)]
struct HairColors {
    main: [u8; 4],
    highlight: [u8; 4],
    shadow: [u8; 4],
}

fn hair_palette(id: &str) -> HairColors {
    match id {
        "hair_ink" => HairColors {
            main: palette::DEEP_SLATE,
            highlight: palette::MUTED_STONE,
            shadow: palette::INK_PLUM,
        },
        "hair_honey" => HairColors {
            main: palette::AMBER_GOLD,
            highlight: palette::HONEY_GLOW,
            shadow: palette::OAK_WARM,
        },
        "hair_terracotta" => HairColors {
            main: palette::TERRACOTTA,
            highlight: palette::CORAL_FISH,
            shadow: palette::SOFT_BERRY,
        },
        "hair_silver" => HairColors {
            main: palette::WATER_FOAM,
            highlight: palette::CREAM_PAPER,
            shadow: palette::MUTED_STONE,
        },
        _ => HairColors {
            main: palette::BARK_DARK,
            highlight: palette::CEDAR_BASE,
            shadow: palette::BARK_DARK,
        },
    }
}

#[derive(Clone, Copy)]
struct ShirtColors {
    main: [u8; 4],
    light: [u8; 4],
    dark: [u8; 4],
    striped: bool,
}

fn shirt_palette(id: &str) -> ShirtColors {
    match id {
        "shirt_cream" => ShirtColors {
            main: palette::CREAM_PAPER,
            light: palette::WATER_FOAM,
            dark: palette::PARCHMENT_MID,
            striped: false,
        },
        "shirt_sage" => ShirtColors {
            main: palette::SAGE_LEAF,
            light: palette::SPROUT_TIP,
            dark: palette::PINE_BASE,
            striped: false,
        },
        "shirt_sailor" => ShirtColors {
            main: palette::CREAM_PAPER,
            light: palette::WATER_FOAM,
            dark: palette::RIVER_DEEP,
            striped: true,
        },
        "shirt_berry" => ShirtColors {
            main: palette::SOFT_BERRY,
            light: palette::CORAL_FISH,
            dark: palette::DEEP_SLATE,
            striped: false,
        },
        "shirt_navy" => ShirtColors {
            main: palette::RIVER_DEEP,
            light: palette::DENIM_COZY,
            dark: palette::DEEP_SLATE,
            striped: false,
        },
        _ => ShirtColors {
            main: palette::TERRACOTTA,
            light: palette::CORAL_FISH,
            dark: palette::SOFT_BERRY,
            striped: false,
        },
    }
}

#[derive(Clone, Copy)]
struct ScarfColors {
    main: [u8; 4],
    light: [u8; 4],
    dark: [u8; 4],
}

fn scarf_palette(id: &str) -> Option<ScarfColors> {
    match id {
        "scarf_none" | "none" => None,
        "scarf_moss" => Some(ScarfColors {
            main: palette::PINE_BASE,
            light: palette::SAGE_LEAF,
            dark: palette::MOSS_SHADOW,
        }),
        "scarf_amber" => Some(ScarfColors {
            main: palette::AMBER_GOLD,
            light: palette::HONEY_GLOW,
            dark: palette::OAK_WARM,
        }),
        "scarf_pearl" => Some(ScarfColors {
            main: palette::CREAM_PAPER,
            light: palette::WATER_FOAM,
            dark: palette::PARCHMENT_MID,
        }),
        _ => Some(ScarfColors {
            main: palette::TERRACOTTA,
            light: palette::CORAL_FISH,
            dark: palette::SOFT_BERRY,
        }),
    }
}

#[derive(Clone, Copy)]
struct PantsColors {
    main: [u8; 4],
    light: [u8; 4],
    dark: [u8; 4],
    is_shorts: bool,
}

fn pants_palette(id: &str) -> PantsColors {
    match id {
        "pants_cargo" => PantsColors {
            main: palette::PINE_BASE,
            light: palette::SAGE_LEAF,
            dark: palette::MOSS_SHADOW,
            is_shorts: false,
        },
        "pants_khaki" => PantsColors {
            main: palette::SAND_HIGHLIGHT,
            light: palette::PARCHMENT_MID,
            dark: palette::OAK_WARM,
            is_shorts: false,
        },
        "pants_shorts" => PantsColors {
            main: palette::TERRACOTTA,
            light: palette::CORAL_FISH,
            dark: palette::SOFT_BERRY,
            is_shorts: true,
        },
        "pants_slate" => PantsColors {
            main: palette::DEEP_SLATE,
            light: palette::MUTED_STONE,
            dark: palette::INK_PLUM,
            is_shorts: false,
        },
        _ => PantsColors {
            main: palette::DENIM_COZY,
            light: palette::RIVER_SHALLOW,
            dark: palette::RIVER_DEEP,
            is_shorts: false,
        },
    }
}

#[derive(Clone, Copy)]
struct BootsColors {
    main: [u8; 4],
    light: [u8; 4],
    dark: [u8; 4],
    is_sandal: bool,
}

fn boots_palette(id: &str) -> BootsColors {
    match id {
        "boots_rain" => BootsColors {
            main: palette::AMBER_GOLD,
            light: palette::HONEY_GLOW,
            dark: palette::OAK_WARM,
            is_sandal: false,
        },
        "boots_sneaker" => BootsColors {
            main: palette::CREAM_PAPER,
            light: palette::WATER_FOAM,
            dark: palette::TERRACOTTA,
            is_sandal: false,
        },
        "boots_sandal" => BootsColors {
            main: palette::OAK_WARM,
            light: palette::SAND_HIGHLIGHT,
            dark: palette::CEDAR_BASE,
            is_sandal: true,
        },
        "boots_moss" => BootsColors {
            main: palette::PINE_BASE,
            light: palette::SAGE_LEAF,
            dark: palette::MOSS_SHADOW,
            is_sandal: false,
        },
        _ => BootsColors {
            main: palette::CEDAR_BASE,
            light: palette::OAK_WARM,
            dark: palette::BARK_DARK,
            is_sandal: false,
        },
    }
}

#[derive(Clone, Copy)]
enum Expression {
    Normal,
    Focus,
    Happy,
    Cozy,
}

#[derive(Clone, Copy)]
enum ArmsMode {
    Hold,
    CastBack,
    CastUp,
    CastFwd,
    Reel,
    CatchUp,
    Mug,
}

/// Renders the complete modular chibi Angler paper-doll (`32x32` logical px) at integer `scale` (`1`, `2`, or `3`).
/// Supports all 5 animation states (`Waiting`, `Casting`, `Reeling`, `Caught`, `BreakCoffee`),
/// all 8 Angler customization slots, and optional real-time `TimeOfDay` palette tinting.
#[allow(clippy::too_many_arguments)]
pub fn render_angler_paperdoll(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    appearance: &AnglerAppearance,
    phase: &FishingPhase,
    char_frame: usize,
    dst_x: i32,
    dst_y: i32,
    scale: i32,
    tod: Option<TimeOfDay>,
) {
    render_angler_paperdoll_ext(
        fb,
        assets,
        appearance,
        phase,
        char_frame,
        dst_x,
        dst_y,
        scale,
        tod,
        false,
        i32::MIN,
        i32::MAX,
    );
}

#[allow(clippy::too_many_arguments)]
pub fn render_angler_paperdoll_ext(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    appearance: &AnglerAppearance,
    phase: &FishingPhase,
    char_frame: usize,
    dst_x: i32,
    dst_y: i32,
    scale: i32,
    tod: Option<TimeOfDay>,
    flip_x: bool,
    min_y: i32,
    max_y: i32,
) {
    let f = char_frame % 4;
    let (head_dy, body_dx, body_dy, scarf_frame, expr, arms, show_steam) = match phase {
        FishingPhase::Waiting => {
            let hdy = [0, 0, 1, 0][f];
            (hdy, 0, 0, f, Expression::Normal, ArmsMode::Hold, false)
        }
        FishingPhase::Casting => {
            let cfg = [
                (0, 1, ArmsMode::CastBack),
                (-1, 0, ArmsMode::CastUp),
                (0, -1, ArmsMode::CastFwd),
                (0, 0, ArmsMode::Hold),
            ][f];
            (cfg.0, cfg.1, 0, (f + 1) % 4, Expression::Focus, cfg.2, false)
        }
        FishingPhase::Reeling => {
            let cfg = [(0, 1), (-1, 2), (0, 1), (0, 2)][f];
            (cfg.0, cfg.1, 0, f, Expression::Focus, ArmsMode::Reel, false)
        }
        FishingPhase::Caught { .. } => {
            let cfg = [(0, 0), (-1, -1), (0, -1), (0, 0)][f];
            (
                cfg.0,
                0,
                cfg.1,
                (f + 2) % 4,
                Expression::Happy,
                ArmsMode::CatchUp,
                false,
            )
        }
        FishingPhase::BreakCoffee => {
            let hdy = [0, 0, 1, 0][f];
            (hdy, 0, 0, f, Expression::Cozy, ArmsMode::Mug, true)
        }
    };

    let bx = 16 + body_dx;
    let by = 19 + body_dy;
    let hx = 16 + body_dx;
    let hy = 9 + head_dy + body_dy;

    let skin = skin_palette(&appearance.skin);
    let hair = hair_palette(&appearance.hair);
    let shirt = shirt_palette(&appearance.shirt);
    let scarf = scarf_palette(&appearance.scarf);
    let pants = pants_palette(&appearance.pants);
    let boots = boots_palette(&appearance.boots);

    let mut c: MiniCanvas<32, 32> = MiniCanvas::new();

    // -------------------------------------------------------------------------
    // 1. Fluttering scarf tail behind back (right side, 4-frame wind wave)
    // -------------------------------------------------------------------------
    if let Some(sc) = scarf {
        let tails: [[(i32, i32); 5]; 4] = [
            [(6, 0), (7, 0), (8, 0), (9, 1), (8, 1)],
            [(6, 0), (7, 0), (8, -1), (9, 0), (10, 0)],
            [(6, 0), (7, 0), (8, 0), (9, 0), (10, 1)],
            [(6, 0), (7, 0), (8, 1), (9, 1), (8, 0)],
        ];
        for (i, (dx, dy)) in tails[scarf_frame % 4].iter().enumerate() {
            let col = if i <= 1 {
                sc.light
            } else if i < 4 {
                sc.main
            } else {
                sc.dark
            };
            c.put(bx + dx, by + dy, col);
        }
    }

    // -------------------------------------------------------------------------
    // 2. Torso base (Shirt layer — always rendered underneath Outer/Vest)
    // -------------------------------------------------------------------------
    let torso_mask: [&str; 6] = [
        "..XXXXX..",
        ".XXXXXXX.",
        ".XXXXXXX.",
        ".XXXXXXX.",
        "XXXXXXXX.",
        "XXXXXXXX.",
    ];
    for (dy, row) in torso_mask.iter().enumerate() {
        for (dx, ch) in row.bytes().enumerate() {
            if ch != b'X' {
                continue;
            }
            let col = if shirt.striped {
                if dy % 2 == 0 {
                    if dx < 6 {
                        shirt.main
                    } else {
                        palette::PARCHMENT_MID
                    }
                } else {
                    shirt.dark
                }
            } else if dy == 0 && dx <= 4 {
                shirt.light
            } else if dx >= 6 {
                shirt.dark
            } else {
                shirt.main
            };
            c.put(bx - 2 + dx as i32, by + 1 + dy as i32, col);
        }
    }

    // -------------------------------------------------------------------------
    // 3. Outer / Vest / Coat Layer (distinct silhouettes over Shirt!)
    // -------------------------------------------------------------------------
    match appearance.outer.as_str() {
        "outer_none" | "none" => {
            // Let the shirt show cleanly! Add subtle cozy collar dot if no scarf
            if scarf.is_none() {
                c.put(bx, by + 1, shirt.light);
                c.put(bx + 1, by + 1, shirt.dark);
            }
        }
        "outer_vest" => {
            // Angler Utility Pocket Vest (oak_warm + sand_highlight + twin pockets + collar)
            let vest: [&str; 6] = [
                "..S...S..",
                ".OS.O.SO.",
                ".OOCOCOO.",
                ".OAOAOAO.",
                "OOCOCOCOO",
                "CCOOOOOCC",
            ];
            for (dy, row) in vest.iter().enumerate() {
                for (dx, ch) in row.bytes().enumerate() {
                    let col = match ch {
                        b'S' => palette::SAND_HIGHLIGHT,
                        b'O' => palette::OAK_WARM,
                        b'C' => palette::CEDAR_BASE,
                        b'A' => palette::AMBER_GOLD,
                        _ => continue,
                    };
                    c.put(bx - 2 + dx as i32, by + 1 + dy as i32, col);
                }
            }
        }
        "outer_raincoat" => {
            // Bright Amber/Honey Waterproof Rain Slicker with lapel & flared hem
            let coat: [&str; 6] = [
                "..HHAAO..",
                ".HHAOAAO.",
                ".HAAKAAO.",
                ".HAAOAAO.",
                "HHAAKAAOO",
                "OOAAAAOOO",
            ];
            for (dy, row) in coat.iter().enumerate() {
                for (dx, ch) in row.bytes().enumerate() {
                    let col = match ch {
                        b'H' => palette::HONEY_GLOW,
                        b'A' => palette::AMBER_GOLD,
                        b'O' => palette::OAK_WARM,
                        b'K' => palette::CEDAR_BASE,
                        _ => continue,
                    };
                    c.put(bx - 2 + dx as i32, by + 1 + dy as i32, col);
                }
            }
        }
        "outer_haori" => {
            // Traditional Pine & Sage Bamboo Haori coat with crisp Cream collar lapel
            let haori: [&str; 6] = [
                "..PS.SP..",
                ".SP...PS.",
                ".SP.C.PG.",
                ".SP.C.PG.",
                "SSPG.GGMM",
                "PPGGGGMMM",
            ];
            for (dy, row) in haori.iter().enumerate() {
                for (dx, ch) in row.bytes().enumerate() {
                    let col = match ch {
                        b'S' => palette::SAGE_LEAF,
                        b'P' => palette::CREAM_PAPER,
                        b'G' => palette::PINE_BASE,
                        b'M' => palette::MOSS_SHADOW,
                        b'C' => palette::PARCHMENT_MID,
                        _ => continue,
                    };
                    c.put(bx - 2 + dx as i32, by + 1 + dy as i32, col);
                }
            }
        }
        "outer_cardigan" => {
            // Cozy Open Berry Knit Cardigan with cream front trim & buttons
            let card: [&str; 6] = [
                "..C...B..",
                ".CB.P.BB.",
                ".CB.C.BD.",
                ".BB.P.BD.",
                "CBB.B.BDD",
                "DBBBBBDDD",
            ];
            for (dy, row) in card.iter().enumerate() {
                for (dx, ch) in row.bytes().enumerate() {
                    let col = match ch {
                        b'C' => palette::CORAL_FISH,
                        b'B' => palette::SOFT_BERRY,
                        b'D' => palette::DEEP_SLATE,
                        b'P' => palette::CREAM_PAPER,
                        _ => continue,
                    };
                    c.put(bx - 2 + dx as i32, by + 1 + dy as i32, col);
                }
            }
        }
        "outer_heritage" => {
            // Grandpa's Deep Cedar & Honey-Gold Trimmed Heritage Coat (All 4 Bundles Perfection!)
            let coat: [&str; 6] = [
                "..H...H..",
                ".OH.P.HO.",
                ".OC.A.CK.",
                ".OC.P.CK.",
                "OOC.C.CKK",
                "KKAAAAKKK",
            ];
            for (dy, row) in coat.iter().enumerate() {
                for (dx, ch) in row.bytes().enumerate() {
                    let col = match ch {
                        b'H' => palette::HONEY_GLOW,
                        b'A' => palette::AMBER_GOLD,
                        b'O' => palette::OAK_WARM,
                        b'C' => palette::CEDAR_BASE,
                        b'K' => palette::BARK_DARK,
                        b'P' => palette::CREAM_PAPER,
                        _ => continue,
                    };
                    c.put(bx - 2 + dx as i32, by + 1 + dy as i32, col);
                }
            }
        }
        _ => {
            // Default: Classic Denim Overalls (matches art_char.py!)
            let overalls: [&str; 6] = [
                ".........",
                "..DDDDD..",
                "..DADDD..",
                ".DDDDDDD.",
                "DDDDDDDD.",
                "BDDDDDDD.",
            ];
            for (dy, row) in overalls.iter().enumerate() {
                for (dx, ch) in row.bytes().enumerate() {
                    let col = match ch {
                        b'D' => {
                            if dx < 6 {
                                palette::DENIM_COZY
                            } else {
                                palette::RIVER_DEEP
                            }
                        }
                        b'A' => palette::AMBER_GOLD,
                        b'B' => palette::RIVER_DEEP,
                        _ => continue,
                    };
                    c.put(bx - 2 + dx as i32, by + 1 + dy as i32, col);
                }
            }
        }
    }

    // -------------------------------------------------------------------------
    // 4. Seated lower body: Pants (or Beach Shorts showing bare lower legs!)
    // -------------------------------------------------------------------------
    if pants.is_shorts {
        // Upper shorts on thighs/hips + exposed skin-tone lower knee/shin!
        c.rect(bx - 3, by + 5, 3, 3, pants.main);
        c.hline(bx - 3, by + 5, 2, pants.light);
        c.rect(bx - 5, by + 5, 2, 3, skin.base);
        c.put(bx - 5, by + 7, skin.shade);
        c.hline(bx - 2, by + 7, 7, pants.dark);
        c.hline(bx - 1, by + 8, 6, palette::BARK_DARK);
    } else {
        c.rect(bx - 5, by + 5, 4, 3, pants.main);
        c.hline(bx - 5, by + 5, 3, pants.light);
        c.hline(bx - 4, by + 7, 4, pants.dark);
        c.hline(bx - 2, by + 7, 7, pants.dark);
        c.hline(bx - 1, by + 8, 6, palette::BARK_DARK);
    }

    // -------------------------------------------------------------------------
    // 5. Footwear / Boots (tucked down-left)
    // -------------------------------------------------------------------------
    if boots.is_sandal {
        // Woven oak sandal sole + exposed skin toes on top!
        c.hline(bx - 6, by + 7, 2, skin.base);
        c.put(bx - 4, by + 7, boots.main);
        c.hline(bx - 6, by + 8, 3, boots.dark);
        c.put(bx - 5, by + 7, boots.light); // sandal strap
    } else {
        c.rect(bx - 6, by + 7, 3, 2, boots.main);
        c.put(bx - 6, by + 7, boots.light);
        c.put(bx - 4, by + 8, boots.dark);
    }

    // -------------------------------------------------------------------------
    // 6. Front Scarf Wrap + Knot
    // -------------------------------------------------------------------------
    if let Some(sc) = scarf {
        c.hline(bx - 2, by, 9, sc.main);
        c.hline(bx - 1, by, 3, sc.light);
        c.hline(bx - 2, by + 1, 8, sc.main);
        c.put(bx + 4, by + 1, sc.dark);
        c.put(bx + 5, by + 1, sc.dark);
        // Little front scarf knot hanging left
        c.put(bx - 2, by + 2, sc.light);
        c.put(bx - 1, by + 2, sc.main);
        c.put(bx - 2, by + 3, sc.main);
    }

    // -------------------------------------------------------------------------
    // 7. Head + Skin + Hair + Expression
    // -------------------------------------------------------------------------
    let bare_head = appearance.hat == "hat_none" || appearance.hat == "none";
    let head_grid: [&str; 6] = [
        "..HHHHHH..",
        ".FFFFFFFB.",
        ".FFFFFFFB.",
        ".FFFFFFFB.",
        ".FFFFFFFB.",
        "..FFFFFF..",
    ];
    for (dy, row) in head_grid.iter().enumerate() {
        for (dx, ch) in row.bytes().enumerate() {
            let col = match ch {
                b'H' => {
                    if bare_head {
                        hair.main
                    } else {
                        palette::PARCHMENT_MID
                    }
                }
                b'F' => skin.base,
                b'B' => hair.main,
                _ => continue,
            };
            c.put(hx - 4 + dx as i32, hy + 4 + dy as i32, col);
        }
    }
    // Hair tuft on back/right cheek (shows hair color clearly even under hats!)
    c.put(hx + 4, hy + 6, hair.highlight);
    c.put(hx + 4, hy + 7, hair.main);
    c.put(hx + 3, hy + 8, hair.shadow);
    // Warm rosy cheek under left eye
    c.put(hx - 2, hy + 8, skin.blush);

    // Eyes & expression (facing left)
    match expr {
        Expression::Normal => {
            c.put(hx - 2, hy + 6, palette::INK_PLUM);
            c.put(hx - 2, hy + 7, palette::INK_PLUM);
            c.put(hx + 1, hy + 6, palette::INK_PLUM);
            c.put(hx + 1, hy + 7, palette::INK_PLUM);
        }
        Expression::Focus => {
            c.put(hx - 2, hy + 6, palette::INK_PLUM);
            c.put(hx - 2, hy + 7, palette::INK_PLUM);
            c.put(hx + 1, hy + 6, palette::INK_PLUM);
            c.put(hx + 1, hy + 7, palette::INK_PLUM);
            c.put(hx + 2, hy + 6, hair.main);
        }
        Expression::Happy => {
            c.put(hx - 2, hy + 6, palette::INK_PLUM);
            c.put(hx - 1, hy + 7, palette::INK_PLUM);
            c.put(hx + 1, hy + 6, palette::INK_PLUM);
            c.put(hx + 2, hy + 7, palette::INK_PLUM);
            c.put(hx - 3, hy + 8, skin.blush);
            c.put(hx + 2, hy + 8, skin.blush);
        }
        Expression::Cozy => {
            c.put(hx - 2, hy + 7, palette::INK_PLUM);
            c.put(hx - 1, hy + 7, palette::INK_PLUM);
            c.put(hx + 1, hy + 7, palette::INK_PLUM);
            c.put(hx + 2, hy + 7, palette::INK_PLUM);
        }
    }

    // Full fluffy chibi hair crown & bangs when wearing No Hat!
    if bare_head {
        let hair_crown: [&str; 5] = [
            "...LLLLMM...",
            "..LLMMMMMM..",
            ".LLMMMMMMMS.",
            ".MM.MM.MMMS.",
            "........MMS.",
        ];
        for (dy, row) in hair_crown.iter().enumerate() {
            for (dx, ch) in row.bytes().enumerate() {
                let col = match ch {
                    b'L' => hair.highlight,
                    b'M' => hair.main,
                    b'S' => hair.shadow,
                    _ => continue,
                };
                c.put(hx - 5 + dx as i32, hy + 2 + dy as i32, col);
            }
        }
    } else if appearance.hat == "hat_straw" || appearance.hat.is_empty() {
        // Default Cream Bucket Hat baked right inside body outline for crisp classic parity
        let hat_grid: [&str; 6] = [
            "...PPPPPP...",
            "..PPPPPPPp..",
            ".PPPPPPPPpp.",
            ".TTTTTTTTTT.",
            "PPPPPPPPPppp",
            ".pppppppppp.",
        ];
        for (dy, row) in hat_grid.iter().enumerate() {
            for (dx, ch) in row.bytes().enumerate() {
                let col = match ch {
                    b'P' => palette::CREAM_PAPER,
                    b'p' => palette::PARCHMENT_MID,
                    b'T' => {
                        if dx < 8 {
                            palette::TERRACOTTA
                        } else {
                            palette::SOFT_BERRY
                        }
                    }
                    _ => continue,
                };
                c.put(hx - 5 + dx as i32, hy + dy as i32, col);
            }
        }
        c.put(hx - 5, hy + 4, palette::CREAM_PAPER);
        c.put(hx - 4, hy + 4, palette::CREAM_PAPER);
    }

    // -------------------------------------------------------------------------
    // 8. Arms, Sleeves (follows Shirt color, or Coat sleeve for Raincoat/Haori!)
    // -------------------------------------------------------------------------
    let (sl_main, sl_light) = match appearance.outer.as_str() {
        "outer_raincoat" => (palette::AMBER_GOLD, palette::HONEY_GLOW),
        "outer_haori" => (palette::PINE_BASE, palette::SAGE_LEAF),
        "outer_cardigan" => (palette::SOFT_BERRY, palette::CORAL_FISH),
        "outer_heritage" => (palette::CEDAR_BASE, palette::OAK_WARM),
        _ => (
            shirt.main,
            if shirt.striped {
                shirt.dark
            } else {
                shirt.light
            },
        ),
    };

    match arms {
        ArmsMode::Hold => {
            c.rect(bx - 4, by + 2, 3, 2, sl_main);
            c.put(bx - 4, by + 2, sl_light);
            c.put(bx - 5, by + 2, skin.base);
            c.put(bx - 5, by + 3, skin.base);
        }
        ArmsMode::CastBack => {
            c.rect(bx + 2, by - 1, 2, 3, sl_main);
            c.put(bx + 3, by - 2, skin.base);
            c.rect(bx - 3, by + 2, 2, 1, sl_main);
            c.put(bx - 4, by + 2, skin.base);
        }
        ArmsMode::CastUp => {
            c.rect(bx - 3, by - 1, 2, 3, sl_main);
            c.put(bx - 3, by - 2, skin.base);
            c.put(bx - 2, by - 2, skin.base);
        }
        ArmsMode::CastFwd => {
            c.rect(bx - 5, by + 1, 4, 2, sl_main);
            c.put(bx - 5, by + 1, sl_light);
            c.put(bx - 6, by + 1, skin.base);
            c.put(bx - 6, by + 2, skin.base);
        }
        ArmsMode::Reel => {
            c.rect(bx - 4, by + 1, 3, 2, sl_main);
            c.put(bx - 4, by + 1, sl_light);
            c.put(bx - 5, by + 1, skin.base);
            c.put(bx - 4, by + 3, skin.base);
        }
        ArmsMode::CatchUp => {
            c.rect(bx - 4, by - 1, 2, 3, sl_main);
            c.put(bx - 4, by - 2, skin.base);
            c.put(bx - 3, by - 2, skin.base);
            c.rect(bx + 4, by - 1, 2, 3, sl_main);
            c.put(bx + 5, by - 2, skin.base);
        }
        ArmsMode::Mug => {
            c.rect(bx - 3, by + 2, 3, 2, sl_main);
            c.put(bx - 4, by + 3, skin.base);
            // Warm coffee mug
            c.rect(bx - 7, by + 1, 3, 4, palette::CREAM_PAPER);
            c.hline(bx - 7, by + 2, 3, palette::TERRACOTTA);
            c.put(bx - 5, by + 4, palette::PARCHMENT_MID);
            c.put(bx - 8, by + 2, palette::PARCHMENT_MID);
            c.put(bx - 8, by + 3, palette::PARCHMENT_MID);
            c.put(bx - 6, by + 1, palette::BARK_DARK);
        }
    }

    // -------------------------------------------------------------------------
    // 9. Crisp 1px Ink Plum Outline + Optional Coffee Steam
    // -------------------------------------------------------------------------
    c.apply_outline(palette::INK_PLUM);
    if show_steam {
        let steam_frames: [[(i32, i32); 3]; 4] = [
            [(10, 17), (11, 15), (10, 13)],
            [(11, 17), (10, 15), (11, 13)],
            [(10, 16), (11, 14), (10, 12)],
            [(11, 16), (10, 14), (11, 12)],
        ];
        for (i, (sx, sy)) in steam_frames[f].iter().enumerate() {
            c.put(
                *sx,
                *sy,
                if i % 2 == 0 {
                    palette::CREAM_PAPER
                } else {
                    palette::PARCHMENT_MID
                },
            );
        }
    }

    // Blit composite 32x32 paper-doll body onto target framebuffer
    c.blit_to_fb_ext(fb, dst_x, dst_y, scale, tod, flip_x, min_y, max_y);

    // -------------------------------------------------------------------------
    // 10. Custom Hat Sprite Overlay (when wearing any non-default custom Hat)
    // -------------------------------------------------------------------------
    let hat_id = appearance.hat.as_str();
    if !hat_id.is_empty()
        && hat_id != "hat_straw"
        && hat_id != "hat_none"
        && hat_id != "none"
        && crate::core::wardrobe::find_item(hat_id).is_some()
    {
        let sheet = assets.get(hat_id);
        let s = scale.max(1);
        let ox = if flip_x {
            dst_x + (32 - (8 + body_dx) - sheet.frame_width as i32) * s
        } else {
            dst_x + (8 + body_dx) * s
        };
        let oy = dst_y + (3 + head_dy + body_dy) * s;
        blit_sheet_scaled_ext(fb, sheet, 0, ox, oy, s, tod, flip_x, min_y, max_y);
    }
}

fn blit_sheet_scaled(
    fb: &mut Framebuffer,
    sheet: &crate::assets::sprite::SpriteSheet,
    frame_idx: usize,
    dst_x: i32,
    dst_y: i32,
    scale: i32,
    tod: Option<TimeOfDay>,
) {
    blit_sheet_scaled_ext(fb, sheet, frame_idx, dst_x, dst_y, scale, tod, false, i32::MIN, i32::MAX);
}

#[allow(clippy::too_many_arguments)]
fn blit_sheet_scaled_ext(
    fb: &mut Framebuffer,
    sheet: &crate::assets::sprite::SpriteSheet,
    frame_idx: usize,
    dst_x: i32,
    dst_y: i32,
    scale: i32,
    tod: Option<TimeOfDay>,
    flip_x: bool,
    min_y: i32,
    max_y: i32,
) {
    let s = scale.max(1);
    let fw = sheet.frame_width;
    for fy in 0..sheet.frame_height {
        let py = dst_y + (fy as i32) * s;
        for fx in 0..fw {
            let src_x = if flip_x { fw - 1 - fx } else { fx };
            let mut col = sheet.pixel_in_frame(frame_idx, src_x, fy);
            if col[3] == 0 {
                continue;
            }
            if let Some(t) = tod {
                col = apply_time_tint(col, t);
            }
            if s == 1 {
                if py >= min_y && py < max_y {
                    fb.put_pixel(dst_x + fx as i32, py, col);
                }
            } else {
                for dy in 0..s {
                    if py + dy >= min_y && py + dy < max_y {
                        fb.fill_rect(dst_x + (fx as i32) * s, py + dy, s, 1, col);
                    }
                }
            }
        }
    }
}

/// Renders a crisp 16x16 pixel-art icon for any Wardrobe item (Skin, Hair, Hat, Shirt,
/// Outer, Scarf, Pants, Boots) at `scale` (1 or 2). Strictly Cozy Riverbank 24 + Ink Plum outline.
pub fn draw_wardrobe_icon(
    fb: &mut Framebuffer,
    assets: &AssetBank,
    item_id: &str,
    dst_x: i32,
    dst_y: i32,
    scale: i32,
) {
    // Existing & new PNG Hat sprites render directly from AssetBank!
    if item_id.starts_with("hat_") && item_id != "hat_none" {
        let sheet = assets.get(item_id);
        blit_sheet_scaled(fb, sheet, 0, dst_x, dst_y, scale.max(1), None);
        return;
    }

    let mut c: MiniCanvas<16, 16> = MiniCanvas::new();

    if item_id == "hat_none" {
        // Fluffy hair silhouette + cozy sparkle
        c.rect(4, 5, 8, 6, palette::CEDAR_BASE);
        c.rect(5, 4, 6, 2, palette::OAK_WARM);
        c.rect(5, 8, 6, 3, palette::PEACH_SKIN);
        c.put(6, 9, palette::INK_PLUM);
        c.put(9, 9, palette::INK_PLUM);
        c.apply_outline(palette::INK_PLUM);
        c.put(13, 3, palette::HONEY_GLOW);
    } else if item_id.starts_with("skin_") {
        let sk = skin_palette(item_id);
        c.rect(4, 4, 8, 8, sk.base);
        c.rect(5, 3, 6, 10, sk.base);
        c.hline(5, 11, 6, sk.shade);
        c.put(6, 7, palette::INK_PLUM);
        c.put(9, 7, palette::INK_PLUM);
        c.put(5, 9, sk.blush);
        c.put(10, 9, sk.blush);
        c.apply_outline(palette::INK_PLUM);
    } else if item_id.starts_with("hair_") {
        let hr = hair_palette(item_id);
        c.rect(4, 4, 8, 5, hr.main);
        c.rect(3, 6, 10, 4, hr.main);
        c.hline(5, 4, 5, hr.highlight);
        c.hline(4, 5, 3, hr.highlight);
        c.rect(4, 10, 3, 2, hr.shadow);
        c.rect(9, 10, 3, 2, hr.shadow);
        c.apply_outline(palette::INK_PLUM);
    } else if item_id.starts_with("shirt_") {
        let sh = shirt_palette(item_id);
        // Classic pixel-art folded shirt with sleeves
        c.rect(5, 4, 6, 8, sh.main);
        c.rect(2, 5, 3, 4, sh.main);
        c.rect(11, 5, 3, 4, sh.main);
        if sh.striped {
            c.hline(5, 5, 6, sh.dark);
            c.hline(5, 7, 6, sh.dark);
            c.hline(5, 9, 6, sh.dark);
            c.hline(2, 7, 3, sh.dark);
            c.hline(11, 7, 3, sh.dark);
        } else {
            c.hline(5, 4, 6, sh.light);
            c.hline(2, 5, 3, sh.light);
            c.hline(5, 11, 6, sh.dark);
        }
        // Neck notch
        c.put(7, 4, palette::PARCHMENT_MID);
        c.put(8, 4, palette::PARCHMENT_MID);
        c.apply_outline(palette::INK_PLUM);
    } else if item_id == "outer_none" {
        // Cozy wooden hanger icon
        c.put(7, 3, palette::OAK_WARM);
        c.put(8, 3, palette::OAK_WARM);
        c.put(8, 4, palette::OAK_WARM);
        c.put(7, 5, palette::CEDAR_BASE);
        c.hline(5, 6, 6, palette::OAK_WARM);
        c.hline(3, 7, 10, palette::OAK_WARM);
        c.hline(3, 8, 10, palette::CEDAR_BASE);
        c.apply_outline(palette::INK_PLUM);
    } else if item_id.starts_with("outer_") {
        match item_id {
            "outer_vest" => {
                c.rect(4, 4, 8, 8, palette::OAK_WARM);
                c.hline(4, 4, 8, palette::SAND_HIGHLIGHT);
                c.rect(7, 4, 2, 8, palette::CEDAR_BASE);
                c.rect(5, 8, 2, 2, palette::AMBER_GOLD);
                c.rect(9, 8, 2, 2, palette::AMBER_GOLD);
            }
            "outer_raincoat" => {
                c.rect(4, 4, 8, 9, palette::AMBER_GOLD);
                c.rect(2, 5, 2, 5, palette::AMBER_GOLD);
                c.rect(12, 5, 2, 5, palette::AMBER_GOLD);
                c.hline(4, 4, 8, palette::HONEY_GLOW);
                c.put(7, 6, palette::CEDAR_BASE);
                c.put(7, 9, palette::CEDAR_BASE);
                c.hline(4, 12, 8, palette::OAK_WARM);
            }
            "outer_haori" => {
                c.rect(4, 4, 8, 9, palette::PINE_BASE);
                c.rect(2, 5, 2, 5, palette::SAGE_LEAF);
                c.rect(12, 5, 2, 5, palette::PINE_BASE);
                c.rect(6, 4, 1, 9, palette::CREAM_PAPER);
                c.rect(9, 4, 1, 9, palette::CREAM_PAPER);
                c.rect(7, 4, 2, 9, palette::MOSS_SHADOW);
            }
            "outer_cardigan" => {
                c.rect(4, 4, 8, 8, palette::SOFT_BERRY);
                c.rect(2, 5, 2, 5, palette::SOFT_BERRY);
                c.rect(12, 5, 2, 5, palette::SOFT_BERRY);
                c.hline(4, 4, 8, palette::CORAL_FISH);
                c.rect(7, 5, 2, 7, palette::CREAM_PAPER);
                c.put(7, 7, palette::TERRACOTTA);
                c.put(7, 10, palette::TERRACOTTA);
            }
            "outer_heritage" => {
                c.rect(4, 4, 8, 9, palette::CEDAR_BASE);
                c.rect(2, 5, 2, 5, palette::OAK_WARM);
                c.rect(12, 5, 2, 5, palette::CEDAR_BASE);
                c.rect(6, 4, 1, 9, palette::HONEY_GLOW);
                c.rect(9, 4, 1, 9, palette::AMBER_GOLD);
                c.hline(4, 12, 8, palette::AMBER_GOLD);
            }
            _ => {
                // Denim Overalls
                c.rect(5, 3, 1, 3, palette::DENIM_COZY);
                c.rect(10, 3, 1, 3, palette::DENIM_COZY);
                c.rect(4, 6, 8, 6, palette::DENIM_COZY);
                c.hline(4, 6, 8, palette::RIVER_SHALLOW);
                c.put(6, 7, palette::AMBER_GOLD);
                c.put(9, 7, palette::AMBER_GOLD);
                c.hline(4, 11, 8, palette::RIVER_DEEP);
            }
        }
        c.apply_outline(palette::INK_PLUM);
    } else if item_id == "scarf_none" {
        // Minimal breeze swirl icon
        c.hline(4, 6, 6, palette::RIVER_SHALLOW);
        c.put(10, 5, palette::WATER_FOAM);
        c.hline(5, 9, 7, palette::RIVER_SHALLOW);
        c.put(12, 8, palette::WATER_FOAM);
        c.apply_outline(palette::INK_PLUM);
    } else if item_id.starts_with("scarf_") {
        if let Some(sc) = scarf_palette(item_id) {
            c.rect(3, 5, 10, 3, sc.main);
            c.hline(4, 5, 6, sc.light);
            c.rect(4, 8, 3, 4, sc.main);
            c.rect(9, 8, 3, 3, sc.dark);
            c.put(5, 8, sc.light);
            c.apply_outline(palette::INK_PLUM);
        }
    } else if item_id.starts_with("pants_") {
        let pt = pants_palette(item_id);
        if pt.is_shorts {
            c.rect(4, 4, 8, 4, pt.main);
            c.rect(4, 8, 3, 3, pt.main);
            c.rect(9, 8, 3, 3, pt.main);
            c.hline(4, 4, 8, pt.light);
            c.hline(4, 10, 3, pt.dark);
            c.hline(9, 10, 3, pt.dark);
        } else {
            c.rect(4, 3, 8, 4, pt.main);
            c.rect(4, 7, 3, 6, pt.main);
            c.rect(9, 7, 3, 6, pt.main);
            c.hline(4, 3, 8, pt.light);
            c.hline(4, 12, 3, pt.dark);
            c.hline(9, 12, 3, pt.dark);
        }
        c.apply_outline(palette::INK_PLUM);
    } else if item_id.starts_with("boots_") {
        let bt = boots_palette(item_id);
        if bt.is_sandal {
            c.rect(3, 8, 4, 3, bt.main);
            c.hline(3, 10, 4, bt.dark);
            c.put(4, 8, bt.light);
            c.rect(9, 8, 4, 3, bt.main);
            c.hline(9, 10, 4, bt.dark);
            c.put(10, 8, bt.light);
        } else {
            // Left boot
            c.rect(3, 5, 3, 6, bt.main);
            c.rect(2, 9, 4, 3, bt.main);
            c.put(3, 5, bt.light);
            c.hline(2, 11, 4, bt.dark);
            // Right boot
            c.rect(9, 5, 3, 6, bt.main);
            c.rect(9, 9, 4, 3, bt.main);
            c.put(9, 5, bt.light);
            c.hline(9, 11, 4, bt.dark);
        }
        c.apply_outline(palette::INK_PLUM);
    } else {
        // Fallback to AssetBank (for Charms, Bobbers, Dock Decor, Materials)
        let sheet = assets.get(item_id);
        blit_sheet_scaled(fb, sheet, 0, dst_x, dst_y, scale.max(1), None);
        return;
    }

    c.blit_to_fb(fb, dst_x, dst_y, scale.max(1), None);
}
