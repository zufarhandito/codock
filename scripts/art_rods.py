"""Modular separated 32x32 Fishing Rod sprite strips (20 frames = 640x32 each).

Frame layout per rod strip (frame-locked 1:1 with char_angler_* animations):
  0..3  : idle  (drawn IN FRONT of char_angler_idle)
  4..7  : cast  (drawn IN FRONT of char_angler_cast)
  8..11 : reel  (drawn IN FRONT of char_angler_reel)
  12..15: catch (drawn IN FRONT of char_angler_catch)
  16..19: break (drawn BEHIND char_angler_break, resting against right side)

Adding new rods (Rare, Epic, Legendary, etc.) only requires defining a new
RodStyle or dropping a custom 640x32 PNG into assets/sprites/rods/ and
registering it in assets_manifest.json + data/game_config.json!
"""

from __future__ import annotations
from dataclasses import dataclass
from typing import List, Optional, Tuple
from palette import Canvas, assemble_strip


@dataclass(frozen=True)
class RodStyle:
    handle: str
    mid: str
    tip: str
    accent: Optional[str] = None      # reel / grip wrap accent
    ornament: Optional[str] = None    # leaf bud / golden glint near tip
    bamboo_nodes: bool = False


# Exact polyline paths per animation frame (matching char_angler hand positions)
IDLE_PATHS: List[List[Tuple[int, int]]] = [
    [(12, 22), (8, 18), (4, 14), (1, 11)],
    [(12, 22), (8, 17), (4, 13), (1, 10)],
    [(12, 22), (8, 18), (4, 14), (1, 11)],
    [(12, 22), (8, 18), (4, 15), (1, 12)],
]

CAST_PATHS: List[List[Tuple[int, int]]] = [
    [(19, 18), (22, 13), (25, 8), (28, 4)],
    [(13, 17), (12, 11), (10, 5), (7, 2)],
    [(10, 20), (6, 18), (3, 17), (1, 17)],
    [(12, 22), (8, 17), (4, 13), (1, 11)],
]

REEL_PATHS: List[List[Tuple[int, int]]] = [
    [(12, 20), (8, 15), (4, 13), (1, 16)],
    [(13, 19), (9, 14), (5, 13), (2, 17)],
    [(12, 20), (8, 14), (4, 12), (1, 15)],
    [(13, 20), (9, 15), (5, 14), (2, 18)],
]

CATCH_PATHS: List[List[Tuple[int, int]]] = [
    [(12, 18), (8, 13), (4, 8), (2, 5)],
    [(12, 16), (8, 11), (4, 6), (2, 3)],
    [(12, 17), (8, 12), (4, 7), (2, 4)],
    [(12, 18), (8, 13), (4, 8), (2, 5)],
]

BREAK_PATHS: List[List[Tuple[int, int]]] = [
    [(23, 26), (25, 20), (27, 14), (29, 8)],
    [(23, 26), (25, 20), (27, 14), (29, 8)],
    [(23, 26), (25, 20), (27, 14), (29, 8)],
    [(23, 26), (25, 20), (27, 14), (29, 8)],
]


def _draw_styled_rod_frame(pts: List[Tuple[int, int]], style: RodStyle) -> Canvas:
    c = Canvas(32, 32)
    total_segs = len(pts) - 1
    for i in range(total_segs):
        x0, y0 = pts[i]
        x1, y1 = pts[i + 1]
        col = style.handle if i == 0 else (style.mid if i < total_segs - 1 else style.tip)
        c.line(x0, y0, x1, y1, col)

    # Optional reel / grip accent near the handle joint
    if style.accent:
        hx, hy = pts[0]
        jx, jy = pts[1]
        rx = (hx + jx) // 2
        ry = (hy + jy) // 2
        c.put(rx, ry + 1, style.accent)
        c.put(hx, hy, style.accent)

    # Optional segmented bamboo node highlights
    if style.bamboo_nodes:
        for nx, ny in pts[1:-1]:
            c.put(nx, ny, "sprout_tip")

    # Optional cute tip ornament (sprout leaf for Twig Rod, golden sparkle/tassel for Bamboo Rod)
    if style.ornament:
        tx, ty = pts[-1]
        px, py = pts[-2]
        # Place 1-2px ornament cleanly beside the sub-tip segment
        ox = (tx + px) // 2
        oy = (ty + py) // 2 - 1
        c.put(ox, oy, style.ornament)
        if style.bamboo_nodes:
            c.put(tx, ty, "honey_glow")

    # Crisp 1px Ink Plum outline so every rod reads cleanly on dark & light wallpapers
    c.outline("ink_plum")
    return c


def build_rod_strip(style: RodStyle) -> Canvas:
    frames: List[Canvas] = []
    for path_group in (IDLE_PATHS, CAST_PATHS, REEL_PATHS, CATCH_PATHS, BREAK_PATHS):
        for pts in path_group:
            frames.append(_draw_styled_rod_frame(pts, style))
    assert len(frames) == 20
    return assemble_strip(frames)


def make_rod_twig() -> Canvas:
    """Lv.1 Twig Rod: rustic dark branch rod with tiny sprouting leaf bud."""
    return build_rod_strip(
        RodStyle(
            handle="bark_dark",
            mid="cedar_base",
            tip="oak_warm",
            accent=None,
            ornament="sage_leaf",
            bamboo_nodes=False,
        )
    )


def make_rod_wooden() -> Canvas:
    """Lv.2 Wooden Rod: polished warm oak rod with amber brass reel."""
    return build_rod_strip(
        RodStyle(
            handle="cedar_base",
            mid="oak_warm",
            tip="sand_highlight",
            accent="amber_gold",
            ornament=None,
            bamboo_nodes=False,
        )
    )


def make_rod_bamboo() -> Canvas:
    """Lv.3 Bamboo Rod: master segmented jade bamboo rod with gilded tip & amber reel."""
    return build_rod_strip(
        RodStyle(
            handle="terracotta",
            mid="sage_leaf",
            tip="amber_gold",
            accent="amber_gold",
            ornament="honey_glow",
            bamboo_nodes=True,
        )
    )


def make_rod_cedar() -> Canvas:
    """Lv.4 Master Cedar Rod: rich lacquered cedar-terracotta shaft with gilded gold guides & reel."""
    return build_rod_strip(
        RodStyle(
            handle="bark_dark",
            mid="terracotta",
            tip="amber_gold",
            accent="honey_glow",
            ornament="coral_fish",
            bamboo_nodes=False,
        )
    )


def make_rod_spirit() -> Canvas:
    """Lv.5 River Spirit Rod: luminous water-foam ivory shaft with soft-berry & honey-glow spirit silk."""
    return build_rod_strip(
        RodStyle(
            handle="soft_berry",
            mid="river_shallow",
            tip="water_foam",
            accent="honey_glow",
            ornament="honey_glow",
            bamboo_nodes=True,
        )
    )

