"""Generate all 5 visual review previews (4x nearest-neighbor) into preview/."""

from __future__ import annotations
import json
from pathlib import Path
from typing import List, Tuple
from PIL import Image, ImageDraw

ROOT_DIR = Path(__file__).resolve().parent.parent
ASSETS_DIR = ROOT_DIR / "assets"
PREVIEW_DIR = ROOT_DIR / "preview"
MANIFEST_PATH = ASSETS_DIR / "assets_manifest.json"

SCALE = 4


def _crop_frame(img: Image.Image, fw: int, fh: int, idx: int) -> Image.Image:
    return img.crop((idx * fw, 0, (idx + 1) * fw, fh))


def _alpha_paste(dst: Image.Image, src: Image.Image, pos: Tuple[int, int]) -> None:
    dst.alpha_composite(src, dest=pos)


def _draw_line_px(img: Image.Image, x0: int, y0: int, x1: int, y1: int, rgba: Tuple[int, int, int, int]) -> None:
    """Crisp 1px Bresenham line for the procedural fishing line."""
    px = img.load()
    w, h = img.size
    dx = abs(x1 - x0)
    dy = -abs(y1 - y0)
    sx = 1 if x0 < x1 else -1
    sy = 1 if y0 < y1 else -1
    err = dx + dy
    x, y = x0, y0
    while True:
        if 0 <= x < w and 0 <= y < h:
            px[x, y] = rgba
        if x == x1 and y == y1:
            break
        e2 = 2 * err
        if e2 >= dy:
            err += dy
            x += sx
        if e2 <= dx:
            err += dx
            y += sy


def _draw_focus_bar(scene: Image.Image, progress: float = 0.65) -> None:
    """Layer 10 procedural 4px bottom focus progress bar (y=86..89, x=3..176)."""
    px = scene.load()
    ink = (0x24, 0x1F, 0x2B, 255)
    slate = (0x3B, 0x37, 0x49, 255)
    sage = (0x79, 0xA3, 0x68, 255)
    bar_x0, bar_x1 = 3, 176
    fill_end = (bar_x0 + 1) + int((bar_x1 - bar_x0 - 1) * progress)
    for y in range(86, 90):
        for x in range(bar_x0, bar_x1 + 1):
            if y in (86, 89) or x in (bar_x0, bar_x1):
                px[x, y] = ink
            else:
                px[x, y] = sage if x < fill_end else slate


def _apply_night_tint(img: Image.Image, factor: float = 0.45) -> Image.Image:
    """Apply Codock Nighttime tint (#5A6B9C @ 45%) to opaque pixels."""
    out = img.copy()
    tr, tg, tb = 0x5A, 0x6B, 0x9C
    data = list(out.get_flattened_data() if hasattr(out, "get_flattened_data") else out.getdata())
    tinted = []
    for r, g, b, a in data:
        if a == 0:
            tinted.append((0, 0, 0, 0))
        else:
            nr = int(r * (1.0 - factor) + (r * tr / 255.0) * factor)
            ng = int(g * (1.0 - factor) + (g * tg / 255.0) * factor)
            nb = int(b * (1.0 - factor) + (b * tb / 255.0) * factor)
            tinted.append((nr, ng, nb, a))
    out.putdata(tinted)
    return out


def compose_diorama_frame(
    tick: int = 0,
    bg_rgb: Tuple[int, int, int] = (0x1E, 0x1E, 0x1E),
    night: bool = False,
    show_sparkle: bool = False,
) -> Image.Image:
    """Compose modular organic 180x90 diorama matching scene.rs."""
    mtn_img = Image.open(ASSETS_DIR / "sprites/scenery/scenery_river_mountains_180x44.png").convert("RGBA")
    bg_img = Image.open(ASSETS_DIR / "sprites/scenery/scenery_river_bg_180x90.png").convert("RGBA")
    water_strip = Image.open(ASSETS_DIR / "sprites/scenery/scenery_river_water_180x32.png").convert("RGBA")
    dock_img = Image.open(ASSETS_DIR / "sprites/scenery/scenery_river_dock_64x48.png").convert("RGBA")
    tree_strip = Image.open(ASSETS_DIR / "sprites/scenery/scenery_tree_cozy_32x40.png").convert("RGBA")
    pine_strip = Image.open(ASSETS_DIR / "sprites/scenery/scenery_tree_pine_28x44.png").convert("RGBA")
    bush_strip = Image.open(ASSETS_DIR / "sprites/scenery/scenery_bush_lush_24x16.png").convert("RGBA")
    bamboo_strip = Image.open(ASSETS_DIR / "sprites/scenery/scenery_bamboo_24x44.png").convert("RGBA")
    reeds_strip = Image.open(ASSETS_DIR / "sprites/scenery/scenery_reeds_16x24.png").convert("RGBA")
    rock_img = Image.open(ASSETS_DIR / "sprites/scenery/scenery_rock_mossy_20x16.png").convert("RGBA")
    celestial_strip = Image.open(ASSETS_DIR / "sprites/scenery/scenery_sky_celestials_24x24.png").convert("RGBA")
    cloud_strip = Image.open(ASSETS_DIR / "sprites/scenery/scenery_sky_cloud_24x12.png").convert("RGBA")
    boat_strip = Image.open(ASSETS_DIR / "sprites/boats/boat_starter_bob_48x24.png").convert("RGBA")
    angler_strip = Image.open(ASSETS_DIR / "sprites/char/char_angler_idle_32x32.png").convert("RGBA")
    rod_strip = Image.open(ASSETS_DIR / "sprites/rods/rod_wooden_32x32.png").convert("RGBA")
    bobber_strip = Image.open(ASSETS_DIR / "sprites/props/prop_bobber_8x8.png").convert("RGBA")
    lantern_strip = Image.open(ASSETS_DIR / "sprites/props/prop_lantern_16x16.png").convert("RGBA")
    firefly_strip = Image.open(ASSETS_DIR / "sprites/vfx/fx_firefly_4x4.png").convert("RGBA")
    leaf_strip = Image.open(ASSETS_DIR / "sprites/vfx/fx_leaf_6x6.png").convert("RGBA")

    # Layers 0..7 (world tinted at night; celestials stay full bright)
    backdrop = Image.new("RGBA", (180, 90), (*bg_rgb, 255))
    if night:
        _alpha_paste(backdrop, _crop_frame(celestial_strip, 24, 24, 2 + ((tick // 3) % 2)), (42, 3))
    else:
        _alpha_paste(backdrop, _crop_frame(cloud_strip, 24, 12, 0), (18 + (tick % 6) - 3, 3))
        _alpha_paste(backdrop, _crop_frame(cloud_strip, 24, 12, 1), (70 - (tick % 6) + 3, 6))

    world = Image.new("RGBA", (180, 90), (0, 0, 0, 0))
    # Layer 1: Craggy Mountains
    _alpha_paste(world, mtn_img, (0, 14))
    # Layer 2: Organic Riverbanks & Off-Center River Gorge
    _alpha_paste(world, bg_img, (0, 0))
    # Layer 3: Dense Multi-Layered Swaying Foliage
    _alpha_paste(world, _crop_frame(pine_strip, 28, 44, ((tick // 2) + 1) % 4), (14, 11))
    _alpha_paste(world, _crop_frame(tree_strip, 32, 40, (tick // 2) % 4), (1, 17))
    _alpha_paste(world, _crop_frame(bush_strip, 24, 16, (tick // 2) % 2), (18, 41))
    _alpha_paste(world, _crop_frame(reeds_strip, 16, 24, tick % 4), (25, 35))
    _alpha_paste(world, _crop_frame(bush_strip, 24, 16, ((tick // 2) + 1) % 2), (85, 40))
    _alpha_paste(world, _crop_frame(reeds_strip, 16, 24, (tick + 1) % 4), (99, 35))
    _alpha_paste(world, _crop_frame(pine_strip, 28, 44, ((tick // 2) + 3) % 4), (119, 15))
    _alpha_paste(world, _crop_frame(bamboo_strip, 24, 44, ((tick // 2) + 1) % 4), (135, 14))
    _alpha_paste(world, _crop_frame(tree_strip, 32, 40, ((tick // 2) + 2) % 4), (146, 19))
    _alpha_paste(world, _crop_frame(reeds_strip, 16, 24, (tick + 2) % 4), (113, 35))
    _alpha_paste(world, _crop_frame(bush_strip, 24, 16, (tick // 2) % 2), (152, 43))
    # Layer 4: Animated Organic River Water
    _alpha_paste(world, _crop_frame(water_strip, 180, 32, tick % 4), (0, 54))
    # Layer 5: Drifting leaf
    leaf_f = _crop_frame(leaf_strip, 6, 6, (tick // 2) % 2)
    leaf_x = 135 - (tick * 4) % 90
    leaf_y = 22 + ((tick % 4) in (1, 2)) * 2
    _alpha_paste(world, leaf_f, (leaf_x, leaf_y))
    # Layer 6: Boat, Character + Separated Rod Overlay, Fishing Line & Bobber
    boat_idx = (tick // 2) % 2
    _alpha_paste(world, _crop_frame(boat_strip, 48, 24, boat_idx), (48, 48))
    char_idx = tick % 4
    _alpha_paste(world, _crop_frame(angler_strip, 32, 32, char_idx), (56, 26 + boat_idx))
    _alpha_paste(world, _crop_frame(rod_strip, 32, 32, char_idx), (56, 26 + boat_idx))
    tip_dys = [0, -1, 0, 1]
    rod_tip = (56 + 1, 26 + boat_idx + 11 + tip_dys[char_idx])
    bobber_idx = (tick // 2) % 2
    bobber_anchor = (30 + 4, 63 + bobber_idx + 1)
    line_col = (0xDE, 0xC9, 0xA8, 255) if night else (0x3B, 0x37, 0x49, 255)
    _draw_line_px(world, rod_tip[0], rod_tip[1], bobber_anchor[0], bobber_anchor[1], line_col)
    _alpha_paste(world, _crop_frame(bobber_strip, 8, 8, bobber_idx), (30, 63))
    # Layer 7: Foreground Organic Left Bush/Rocks + Right Dock
    _alpha_paste(world, _crop_frame(bush_strip, 24, 16, (tick // 2) % 2), (1, 55))
    _alpha_paste(world, rock_img, (2, 70))
    _alpha_paste(world, dock_img, (114, 38))

    if night:
        world = _apply_night_tint(world, factor=0.45)

    backdrop.alpha_composite(world, (0, 0))

    # Layer 8: Dock Lantern (FULL BRIGHT at night)
    lantern_idx = (1 + (tick % 2)) if night else 0
    _alpha_paste(backdrop, _crop_frame(lantern_strip, 16, 16, lantern_idx), (152, 28))

    # Layer 9: Nighttime fireflies (FULL BRIGHT)
    if night:
        ff_positions = [
            (132 + (tick % 3), 30 - (tick % 2)),
            (144 - (tick % 2), 20 + (tick % 3)),
            (108 + ((tick + 1) % 3), 38 - ((tick + 1) % 2)),
            (22 + (tick % 2), 42 - ((tick + 1) % 2)),
        ]
        for idx, (fx, fy) in enumerate(ff_positions):
            ff = _crop_frame(firefly_strip, 4, 4, (tick + idx) % 2)
            _alpha_paste(backdrop, ff, (fx, fy))

    # Layer 10: Procedural 4px Focus Progress Bar
    _draw_focus_bar(backdrop, progress=0.62)
    return backdrop


def generate_contact_sheet(
    bg_rgb: Tuple[int, int, int],
    text_rgb: Tuple[int, int, int],
    card_rgb: Tuple[int, int, int],
    border_rgb: Tuple[int, int, int],
    out_path: Path,
) -> None:
    """Build a crisp 4x nearest-neighbor contact sheet showing all assets labeled cleanly."""
    manifest = json.loads(MANIFEST_PATH.read_text(encoding="utf-8"))
    sprites = manifest["sprites"]

    padding = 24
    col_gap = 20
    row_gap = 22
    header_h = 54

    items: List[Tuple[str, str, Image.Image]] = []
    for sid, meta in sprites.items():
        img = Image.open(ASSETS_DIR / meta["path"]).convert("RGBA")
        if sid == "scenery_river_water":
            stacked = Image.new("RGBA", (180, 32 * 4 + 6), (0, 0, 0, 0))
            for f in range(4):
                frame = _crop_frame(img, 180, 32, f)
                stacked.alpha_composite(frame, (0, f * 34))
            scaled = stacked.resize((stacked.width * SCALE, stacked.height * SCALE), Image.Resampling.NEAREST)
            label = f"{sid} (4f stacked, 720x32 strip)"
        elif meta["category"] == "rods":
            # Show 1 key pose from each of the 5 animation states (idle/cast/reel/catch/break) side by side
            poses = [0, 5, 8, 13, 16]
            sample = Image.new("RGBA", (32 * len(poses), 32), (0, 0, 0, 0))
            for i, p_idx in enumerate(poses):
                sample.alpha_composite(_crop_frame(img, 32, 32, p_idx), (i * 32, 0))
            scaled = sample.resize((sample.width * SCALE, sample.height * SCALE), Image.Resampling.NEAREST)
            label = f"{sid} (5 states shown / 20f strip 640x32)"
        else:
            scaled = img.resize((img.width * SCALE, img.height * SCALE), Image.Resampling.NEAREST)
            label = f"{sid} ({img.width}x{img.height}, {meta['frames']}f)"
        items.append((meta["category"], label, scaled))

    sheet_w = 1280
    placements: List[Tuple[int, int, int, int, str, Image.Image]] = []
    cur_x = padding
    cur_y = header_h + padding
    row_h = 0
    label_h = 22
    card_pad = 12

    for _, label, scaled in items:
        card_w = max(scaled.width + card_pad * 2, len(label) * 7 + card_pad * 2, 160)
        card_h = scaled.height + card_pad * 2 + label_h
        if cur_x + card_w + padding > sheet_w and cur_x > padding:
            cur_x = padding
            cur_y += row_h + row_gap
            row_h = 0
        placements.append((cur_x, cur_y, card_w, card_h, label, scaled))
        cur_x += card_w + col_gap
        row_h = max(row_h, card_h)

    sheet_h = cur_y + row_h + padding

    sheet = Image.new("RGBA", (sheet_w, sheet_h), (*bg_rgb, 255))
    draw = ImageDraw.Draw(sheet)

    title = f"CODOCK MVP ASSET PACK - ALL {len(sprites)} SPRITES (4x NEAREST-NEIGHBOR, COZY RIVERBANK 24)"
    draw.text((padding, 18), title, fill=(*text_rgb, 255))

    for (x, y, cw, ch, label, scaled) in placements:
        draw.rectangle([x, y, x + cw - 1, y + ch - 1], fill=(*card_rgb, 255), outline=(*border_rgb, 255))
        draw.text((x + 8, y + 6), label, fill=(*text_rgb, 255))
        sx = x + (cw - scaled.width) // 2
        sy = y + label_h + (ch - label_h - scaled.height) // 2
        sheet.alpha_composite(scaled, (sx, sy))

    out_path.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(out_path, format="PNG")
    print(f"  [OK] {out_path.relative_to(ROOT_DIR)} ({sheet.width}x{sheet.height})")


def main() -> None:
    PREVIEW_DIR.mkdir(parents=True, exist_ok=True)
    print("Generating 5 visual review previews (4x nearest-neighbor)...")

    # 1 & 2: Contact sheets (dark & light)
    generate_contact_sheet(
        bg_rgb=(0x1E, 0x1E, 0x1E),
        text_rgb=(0xF4, 0xEB, 0xD9),
        card_rgb=(0x28, 0x26, 0x2E),
        border_rgb=(0x46, 0x42, 0x52),
        out_path=PREVIEW_DIR / "contact_sheet_dark_4x.png",
    )
    generate_contact_sheet(
        bg_rgb=(0xF5, 0xF5, 0xF5),
        text_rgb=(0x24, 0x1F, 0x2B),
        card_rgb=(0xEA, 0xEA, 0xEE),
        border_rgb=(0xC8, 0xC6, 0xD0),
        out_path=PREVIEW_DIR / "contact_sheet_light_4x.png",
    )

    # 3: Diorama mockup dark 4x (Night cozy lantern glow over #1E1E1E dark IDE/taskbar!)
    diorama_dark = compose_diorama_frame(tick=1, bg_rgb=(0x1E, 0x1E, 0x1E), night=True)
    diorama_dark_4x = diorama_dark.resize((180 * SCALE, 90 * SCALE), Image.Resampling.NEAREST)
    diorama_dark_4x.save(PREVIEW_DIR / "diorama_mockup_dark_4x.png", format="PNG")
    print(f"  [OK] preview/diorama_mockup_dark_4x.png ({diorama_dark_4x.width}x{diorama_dark_4x.height})")

    # 4: Diorama mockup light 4x (Daytime crisp palette over #F5F5F5 light desktop!)
    diorama_light = compose_diorama_frame(tick=0, bg_rgb=(0xF5, 0xF5, 0xF5), night=False)
    diorama_light_4x = diorama_light.resize((180 * SCALE, 90 * SCALE), Image.Resampling.NEAREST)
    diorama_light_4x.save(PREVIEW_DIR / "diorama_mockup_light_4x.png", format="PNG")
    print(f"  [OK] preview/diorama_mockup_light_4x.png ({diorama_light_4x.width}x{diorama_light_4x.height})")

    # 5: Animated looping GIF (4x nearest-neighbor) showing living riverbank (nighttime with lantern glow, rippling water, bobbing boat, breathing angler, fireflies!)
    gif_frames: List[Image.Image] = []
    for tick in range(16):
        fr = compose_diorama_frame(tick=tick, bg_rgb=(0x1E, 0x1E, 0x1E), night=True)
        fr_4x = fr.resize((180 * SCALE, 90 * SCALE), Image.Resampling.NEAREST).convert("RGB")
        gif_frames.append(fr_4x)

    gif_path = PREVIEW_DIR / "anim_preview.gif"
    gif_frames[0].save(
        gif_path,
        save_all=True,
        append_images=gif_frames[1:],
        duration=220,
        loop=0,
        optimize=False,
    )
    print(f"  [OK] preview/anim_preview.gif ({gif_frames[0].width}x{gif_frames[0].height}, {len(gif_frames)} frames)")


if __name__ == "__main__":
    main()
