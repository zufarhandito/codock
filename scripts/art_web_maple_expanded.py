"""Expanded 440x220 Maple Vale Panoramic Multi-Layer Pixel Art (1:1 Authentic Codock Scale!).

Expands Codock's beloved Biome 4 (Maple Vale, 180x135) naturally to widescreen 440x220
at the EXACT same chibi pixel scale (Angler 32x32, Boat 48x24, Deer 20x20, Fox 16x12,
Duck 12x10, Campfire 16x16), using upgraded modular assets:
  - Detailed Half-Timber Plaster Cottages, Lakeside Timber Lodges (porches, flowerboxes,
    mossy shingles, stone chimneys, glowing mullioned windows), & Hilltop Bell Tower
  - Grand Bezier-branched Maple Trees with multi-cluster serrated 5-tone feathery foliage
  - Stone Arch Bridge (left cove) & Weathered Cedar Pier + Lantern Post (right waterfront)
  - 2 seamless horizontal-tileable silky mist planes for genuine multi-layer parallax depth!

Strictly adheres to `Cozy Riverbank 24` palette (`scripts/palette.py`).
"""

from __future__ import annotations

import math
import random
from pathlib import Path
from typing import Tuple
from PIL import Image

from palette import C, Canvas, TRANSPARENT
from art_maple_vale import _draw_bezier_branch, _draw_feathery_crown, _draw_pine

W, H = 440, 220
WATER_Y = 152


def draw_boulder_w(
    cv: Canvas,
    cx: int,
    cy: int,
    rx: int,
    ry: int,
    rng: random.Random,
    moss_top: bool = True,
    leaves_top: bool = True,
) -> None:
    """Granite shoreline boulder with moss cap & fallen maple leaves (full WxH bounds)."""
    for dy in range(-ry, ry + 1):
        for dx in range(-rx, rx + 1):
            nx = dx / max(1.0, float(rx))
            ny = dy / max(1.0, float(ry))
            ang = math.atan2(ny, nx)
            facet = 0.08 * math.sin(ang * 3.0 + cx) + 0.05 * math.cos(ang * 5.0 - cy)
            d = math.sqrt(nx * nx + (ny * (0.95 if dy < 0 else 1.15)) ** 2) + facet
            if d > 1.0:
                continue
            x, y = cx + dx, cy + dy
            if x < 0 or x >= W or y < 0 or y >= H:
                continue
            if d > 0.87 and (dy > 0 or dx > rx * 0.4):
                col = "ink_plum"
            else:
                lit = -nx * 0.55 - ny * 0.70 + (0.14 * math.sin((x - y) * 0.45))
                if moss_top and ny < -0.42 and d < 0.90 and rng.random() < 0.74:
                    col = "pine_base" if lit > 0.22 else "moss_shadow"
                elif lit > 0.40:
                    col = "muted_stone"
                elif lit > -0.15:
                    col = "deep_slate"
                else:
                    col = "ink_plum"
            cv.put(x, y, col)
    if leaves_top:
        for _ in range(max(2, rx // 3)):
            lx = cx + rng.randint(-rx + 2, rx - 2)
            ly = cy - rng.randint(max(1, ry // 2), max(1, ry - 1))
            if 0 <= lx < W and 0 <= ly < H and cv.get(lx, ly)[3] == 255:
                cv.put(lx, ly, rng.choice(["coral_fish", "amber_gold", "terracotta", "honey_glow"]))

PAL_CRIMSON = ("ink_plum", "bark_dark", "soft_berry", "terracotta", "coral_fish")
PAL_BURNT = ("bark_dark", "cedar_base", "terracotta", "coral_fish", "amber_gold")
PAL_GOLDEN = ("bark_dark", "cedar_base", "oak_warm", "amber_gold", "honey_glow")
PAL_RUSSET = ("ink_plum", "bark_dark", "cedar_base", "oak_warm", "sand_highlight")
PALS = [PAL_BURNT, PAL_GOLDEN, PAL_CRIMSON, PAL_RUSSET]


def draw_detailed_chalet(
    cv: Canvas,
    x: int,
    y: int,
    w: int,
    h: int,
    roof_h: int,
    style: str,
    rng: random.Random,
    porch: bool = False,
    lantern_side: str | None = None,
) -> None:
    """Upgraded modular Maple Vale cottage/lodge/tower at authentic 1:1 Codock pixel scale."""
    if style == "timber":
        wall_lit, wall_mid, wall_sh = "oak_warm", "cedar_base", "bark_dark"
        roof_lit, roof_mid, roof_sh = "muted_stone", "deep_slate", "ink_plum"
    elif style == "plaster":
        wall_lit, wall_mid, wall_sh = "cream_paper", "parchment_mid", "sand_highlight"
        roof_lit, roof_mid, roof_sh = "terracotta", "soft_berry", "bark_dark"
    else:  # tower
        wall_lit, wall_mid, wall_sh = "cream_paper", "parchment_mid", "muted_stone"
        roof_lit, roof_mid, roof_sh = "denim_cozy", "deep_slate", "ink_plum"

    # Cobblestone foundation
    for fx in range(x - 1, x + w + 1):
        cv.put(fx, y + h, "muted_stone" if (fx % 3 == 0) else "deep_slate")
        cv.put(fx, y + h + 1, "ink_plum")
        if h >= 18:
            cv.put(fx, y + h - 1, "deep_slate" if fx % 2 == 0 else "muted_stone")

    # Wall body with timber courses or half-timber cross bracing
    for wy in range(y, y + h):
        for wx in range(x, x + w):
            if wx == x or wx == x + w - 1:
                col = "ink_plum"
            elif style == "timber":
                # Horizontal log cabin courses with subtle grain variation
                if wy % 2 == 0:
                    col = wall_sh if wx > x + int(w * 0.72) else wall_mid
                else:
                    col = wall_lit if wx < x + int(w * 0.58) else wall_mid
            else:
                # Half-timber framing (horizontal + vertical + subtle corner diagonal)
                is_beam = (
                    wy == y
                    or wy == y + h // 2
                    or wx == x + 1
                    or wx == x + w - 2
                    or (w >= 24 and wx == x + w // 2)
                )
                if is_beam:
                    col = "bark_dark" if style == "plaster" else "deep_slate"
                elif wx > x + int(w * 0.72):
                    col = wall_sh
                elif wx < x + int(w * 0.34):
                    col = wall_lit
                else:
                    col = wall_mid
            cv.put(wx, wy, col)

    # Stone chimney with cap (non-tower)
    if style != "tower":
        chx = x + w - 6
        for cy in range(y - roof_h - 3, y - 1):
            cv.put(chx, cy, "muted_stone" if cy % 2 == 0 else "deep_slate")
            cv.put(chx + 1, cy, "deep_slate")
            cv.put(chx + 2, cy, "ink_plum")
        for dx in range(-1, 4):
            cv.put(chx + dx, y - roof_h - 3, "ink_plum")

    # Pitched shingled roof with moss tufts & warm autumn fallen leaves
    for r in range(roof_h):
        ry = y - roof_h + r
        factor = 0.46 if style == "tower" else 0.34
        inset = int(round((roof_h - 1 - r) * (w * factor) / max(1, roof_h - 1)))
        rx0 = x - 2 + inset
        rx1 = x + w + 1 - inset
        for rx in range(rx0, rx1 + 1):
            if r == roof_h - 1 or rx == rx0 or rx == rx1:
                col = "ink_plum"
            elif r == 0:
                col = roof_lit
            else:
                shingle = (rx + r * 2) % 3 == 0
                if rx < x + w // 2:
                    col = roof_mid if shingle else roof_lit
                else:
                    col = roof_sh if shingle else roof_mid
                # Moss & autumn leaf accents on roof
                if r > 2 and r < roof_h - 2 and rng.random() < 0.045:
                    col = "pine_base" if rng.random() < 0.55 else "amber_gold"
            cv.put(rx, ry, col)

    # Roof ridge highlight & tower spire
    if style == "tower":
        cx = x + w // 2
        for ty in range(y - roof_h - 6, y - roof_h):
            cv.put(cx, ty, "ink_plum" if ty > y - roof_h - 3 else "deep_slate")
        cv.put(cx, y - roof_h - 4, "honey_glow")
    elif w >= 28:
        # Cozy attic dormer gable!
        gx = x + 4
        gw = 11
        for gr in range(5):
            gy = y - 1 - gr
            for gdx in range(gr, gw - gr):
                cv.put(gx + gdx, gy, "cream_paper" if (gdx > gr and gdx < gw - gr - 1) else "ink_plum")
        cv.rect(gx + 4, y - 3, 3, 2, "honey_glow")
        cv.put(gx + 5, y - 2, "amber_gold")

    # Warm glowing mullioned windows + flower boxes + arched wooden door
    if style == "tower":
        cx = x + w // 2
        cv.rect(cx - 2, y + 3, 5, 5, "ink_plum")
        cv.rect(cx - 1, y + 4, 3, 3, "honey_glow")
        cv.put(cx, y + 5, "bark_dark")
        if h >= 18:
            cv.rect(cx - 2, y + 11, 5, 4, "ink_plum")
            cv.rect(cx - 1, y + 12, 3, 2, "amber_gold")
    else:
        rows = [y + 3, y + 10] if h >= 17 else [y + 3]
        if w >= 34:
            cols = [x + 4, x + 12, x + w // 2 - 1, x + w - 9]
        elif w >= 26:
            cols = [x + 4, x + w // 2 - 2, x + w - 8]
        else:
            cols = [x + 4, x + w - 8]
        for ri, wy in enumerate(rows):
            for ci, wx in enumerate(cols):
                is_door = ri == len(rows) - 1 and (
                    (len(cols) == 3 and ci == 1) or (len(cols) == 4 and ci == 2)
                )
                if is_door:
                    dh = max(6, (y + h) - wy)
                    cv.rect(wx - 1, wy - 1, 6, dh + 1, "ink_plum")
                    cv.rect(wx, wy, 4, dh, "bark_dark")
                    cv.rect(wx + 1, wy + 1, 2, dh - 1, "cedar_base")
                    cv.put(wx + 2, wy + dh // 2, "amber_gold")
                    continue
                # 5x5 warm glowing mullioned window
                cv.rect(wx - 1, wy - 1, 5, 5, "ink_plum")
                cv.rect(wx, wy, 3, 3, "amber_gold")
                cv.put(wx, wy, "honey_glow")
                cv.put(wx + 2, wy, "honey_glow")
                cv.put(wx + 1, wy + 1, "bark_dark")
                # Tiny flower box beneath upper/ground windows on plaster cottages
                if style == "plaster" and wy + 4 < y + h:
                    cv.rect(wx - 1, wy + 4, 5, 1, "cedar_base")
                    cv.put(wx, wy + 3, "coral_fish")
                    cv.put(wx + 2, wy + 3, "sage_leaf")

    # Optional wooden waterfront porch railing & warm hanging lantern
    if porch:
        py = y + h - 4
        for px_i in range(x - 2, x + w + 2):
            cv.put(px_i, py, "oak_warm" if px_i % 2 == 0 else "sand_highlight")
            cv.put(px_i, py + 4, "bark_dark")
            if (px_i - x) % 5 == 0:
                for dy in range(1, 5):
                    cv.put(px_i, py + dy, "cedar_base")
    if lantern_side in ("left", "right"):
        lx = x - 3 if lantern_side == "left" else x + w + 2
        ly = y + h - 9
        cv.put(lx, ly - 1, "ink_plum")
        cv.put(lx - (1 if lantern_side == "right" else -1), ly - 1, "bark_dark")
        cv.rect(lx - 1, ly, 3, 4, "ink_plum")
        cv.put(lx, ly + 1, "honey_glow")
        cv.put(lx, ly + 2, "amber_gold")


def draw_grand_maple(
    cv: Canvas,
    bx: int,
    by: int,
    trunk_h: int,
    pal5: Tuple[str, str, str, str, str],
    rng: random.Random,
    lean: int = 0,
) -> None:
    """Lush, gnarled Bezier-branched autumn maple tree with 6-8 serrated foliage clusters."""
    top_x = bx + lean
    top_y = by - trunk_h
    # Main gnarled cedar trunk
    _draw_bezier_branch(
        cv,
        (bx, by),
        (bx + lean * 0.35 - 2, by - trunk_h * 0.5),
        (top_x, top_y + 4),
        4.4,
        2.2,
        "ink_plum",
        "bark_dark",
        "cedar_base",
        steps=24,
    )
    # Spreading left & right structural boughs
    _draw_bezier_branch(
        cv,
        (bx + lean * 0.6, top_y + 10),
        (top_x - 10, top_y + 2),
        (top_x - 17, top_y - 2),
        2.6,
        1.1,
        "ink_plum",
        "bark_dark",
        "oak_warm",
        steps=16,
    )
    _draw_bezier_branch(
        cv,
        (bx + lean * 0.6, top_y + 9),
        (top_x + 9, top_y + 1),
        (top_x + 16, top_y - 3),
        2.5,
        1.1,
        "ink_plum",
        "bark_dark",
        "oak_warm",
        steps=16,
    )
    # Mossy root flare
    for dx in (-4, -3, -2, 2, 3):
        cv.put(bx + dx, by, "bark_dark" if abs(dx) < 3 else "moss_shadow")
        cv.put(bx + dx, by + 1, "ink_plum")

    # 7 lush overlapping serrated feathery autumn leaf clusters (NOT a round oval!)
    clusters = [
        (top_x - 14, top_y + 2, 10, 7),
        (top_x + 13, top_y + 1, 10, 7),
        (top_x - 7, top_y - 5, 11, 8),
        (top_x + 7, top_y - 6, 11, 8),
        (top_x, top_y - 10, 10, 7),
        (top_x - 18, top_y - 3, 7, 5),
        (top_x + 17, top_y - 4, 7, 5),
    ]
    for cx, cy, rx, ry in clusters:
        _draw_feathery_crown(cv, int(cx), int(cy), rx, ry, pal5, rng)


def draw_stone_bridge(cv: Canvas, x0: int, water_y: int, span: int = 44) -> None:
    """Cozy arched stone footbridge over the left autumn inlet."""
    mid = x0 + span // 2
    for dx in range(span):
        x = x0 + dx
        u = (dx - span / 2.0) / (span / 2.0)
        arch_lift = int(round((1.0 - u * u) * 7.5))
        deck_y = water_y - 3 - arch_lift
        # Parapet railing stones
        cv.put(x, deck_y - 3, "ink_plum" if dx % 4 == 0 else "sand_highlight")
        cv.put(x, deck_y - 2, "muted_stone" if dx % 2 == 0 else "deep_slate")
        cv.put(x, deck_y - 1, "oak_warm" if dx % 3 == 0 else "cedar_base")
        cv.put(x, deck_y, "ink_plum")
        # Stone arch underside
        arch_bot = water_y - int(round(max(0.0, 1.0 - (u * 1.15) ** 2) * 6.5))
        for y in range(deck_y + 1, arch_bot + 1):
            col = "deep_slate" if (x + y) % 3 == 0 else ("muted_stone" if y < deck_y + 3 else "ink_plum")
            cv.put(x, y, col)
    # Stone bridge lantern on center parapet
    cv.rect(mid - 1, water_y - 16, 3, 4, "ink_plum")
    cv.put(mid, water_y - 15, "honey_glow")
    cv.put(mid, water_y - 14, "amber_gold")


def draw_cedar_pier(cv: Canvas, x0: int, y_deck: int, length: int = 64, rng: random.Random | None = None) -> None:
    """Weathered cedar wooden fishing pier anchored onto a cozy mossy granite mini-island!"""
    if rng is None:
        rng = random.Random(202699)

    waterline_y = y_deck + 20  # Perspective water plane shared by pier pilings & mini-island

    # 1. Cozy Mossy Granite Mini-Island anchoring the RIGHT end of the pier (x0 + length - 4 .. +58)
    ix0 = x0 + length - 4
    ix1 = min(W - 1, ix0 + 58)
    icx = (ix0 + ix1) * 0.5
    irx = (ix1 - ix0) * 0.5

    # Soft submerged water shadow directly beneath the island shoreline
    for x in range(ix0 - 2, ix1 + 3):
        u = (x - icx) / max(1.0, irx + 2.0)
        if abs(u) > 1.0:
            continue
        for dy in range(1, 5):
            if abs(u) < 1.0 - dy * 0.08:
                cv.put(x, waterline_y + dy, "river_deep" if dy <= 2 else "deep_slate")

    # Main rocky granite island embankment + mossy grassy top plateau
    for x in range(ix0, ix1 + 1):
        u = (x - icx) / max(1.0, irx)
        if abs(u) > 1.0:
            continue
        dome = math.sqrt(max(0.0, 1.0 - u * u))
        top_y = int(round(y_deck + 2 - dome * 9.0 - 1.4 * math.sin(x * 0.24)))
        bot_y = int(round(waterline_y - (1.0 - dome) * 3.5))
        moss_hang = 3 + ((x * 7) % 3) if abs(u) < 0.82 else 2
        for y in range(top_y, bot_y + 1):
            d_top = y - top_y
            if y == top_y:
                col = "ink_plum" if abs(u) > 0.88 else ("sage_leaf" if (x % 3 != 0) else "pine_base")
            elif d_top <= moss_hang:
                # Lush overhanging mossy turf with warm autumn grass highlights
                if d_top == moss_hang:
                    col = "moss_shadow" if (x % 2 == 0) else "bark_dark"
                elif (x + y * 2) % 4 == 0 and d_top <= 2:
                    col = "sage_leaf"
                else:
                    col = "pine_base" if d_top <= 2 else "moss_shadow"
            elif y == bot_y:
                col = "ink_plum"
            else:
                # Natural horizontal stone blocks & faceted boulders (no diagonal striping!)
                block_row = (y - top_y) // 4
                block_off = (block_row % 2) * 5
                is_seam = ((y - top_y) % 4 == 0) or ((x + block_off) % 9 == 0)
                lit = -u * 0.50 - ((y - top_y) / max(1.0, bot_y - top_y)) * 0.35 + 0.12 * math.sin(x * 0.7 + block_row)
                if is_seam and y > top_y + moss_hang + 1:
                    col = "ink_plum" if lit < 0.05 else "deep_slate"
                elif lit > 0.12:
                    col = "muted_stone"
                elif lit > -0.30:
                    col = "deep_slate"
                else:
                    col = "ink_plum"
            cv.put(x, y, col)
        # Waterline foam collar around the island base
        if abs(u) < 0.96 and (x % 4 != 0):
            cv.put(x, bot_y + 1, "water_foam")

    # Small shoreline framing boulders hugging the island base for organic coastline
    draw_boulder_w(cv, ix0 + 3, waterline_y - 2, 7, 4, rng, moss_top=True, leaves_top=False)
    draw_boulder_w(cv, ix1 - 4, waterline_y - 2, 8, 4, rng, moss_top=True, leaves_top=False)

    # Fallen autumn maple leaves scattered on the island turf
    for _ in range(10):
        lx = rng.randint(ix0 + 5, ix1 - 6)
        u = (lx - icx) / max(1.0, irx)
        dome = math.sqrt(max(0.0, 1.0 - u * u))
        ly = int(round(y_deck + 2 - dome * 8.5)) + rng.randint(1, 3)
        cv.put(lx, ly, rng.choice(["amber_gold", "coral_fish", "terracotta", "honey_glow"]))

    # Cozy island props: mossy rock, mini crimson-gold maple shrub, wooden crate & mooring post!
    # Mini maple shrub on the back-right of the island
    shrub_x = ix0 + 30
    shrub_y = y_deck - 5
    cv.rect(shrub_x, shrub_y - 4, 2, 6, "bark_dark")
    cv.put(shrub_x, shrub_y - 3, "cedar_base")
    _draw_feathery_crown(cv, shrub_x - 3, shrub_y - 7, 9, 6, PAL_CRIMSON, rng)
    _draw_feathery_crown(cv, shrub_x + 4, shrub_y - 6, 8, 5, PAL_GOLDEN, rng)

    # Stacked wooden crate & mooring barrel near pier landing
    cx_crate = ix0 + 10
    cy_crate = y_deck - 6
    cv.rect(cx_crate, cy_crate, 9, 8, "ink_plum")
    cv.rect(cx_crate + 1, cy_crate + 1, 7, 6, "cedar_base")
    cv.rect(cx_crate + 1, cy_crate + 1, 7, 1, "sand_highlight")
    cv.rect(cx_crate + 2, cy_crate + 3, 5, 1, "bark_dark")
    cv.put(cx_crate + 4, cy_crate + 2, "oak_warm")
    cv.put(cx_crate + 4, cy_crate + 5, "oak_warm")
    # Small warm stone garden lantern beside the crate
    slx = ix0 + 21
    sly = y_deck - 10
    cv.rect(slx, sly + 6, 5, 2, "deep_slate")
    cv.rect(slx + 1, sly + 3, 3, 3, "muted_stone")
    cv.rect(slx + 1, sly + 1, 3, 2, "ink_plum")
    cv.put(slx + 2, sly + 2, "honey_glow")
    cv.rect(slx, sly, 5, 1, "ink_plum")
    cv.rect(slx + 1, sly - 1, 3, 1, "muted_stone")

    # 2. Wooden pilings into the mirror lake (matching exact island waterline!)
    for px_i in range(x0 + 5, x0 + length - 4, 17):
        for dy in range(5, 20):
            col_l = "ink_plum"
            col_m = "cedar_base" if dy < 14 else "bark_dark"
            cv.put(px_i, y_deck + dy, col_l)
            cv.put(px_i + 1, y_deck + dy, col_m)
            cv.put(px_i + 2, y_deck + dy, "bark_dark")
            cv.put(px_i + 3, y_deck + dy, col_l)
        # Waterline foam collar
        for dx in range(-2, 6):
            cv.put(px_i + dx, waterline_y, "water_foam")

    # 3. Planked cedar deck (extending solidly into the island bank on the right!)
    for dx in range(length + 5):
        x = x0 + dx
        for dy in range(6):
            if dy == 0 or dy == 5 or dx == 0 or dx == length + 4:
                col = "ink_plum"
            elif dx % 6 == 0:
                col = "bark_dark"
            elif dy == 1:
                col = "sand_highlight"
            elif dy <= 3:
                col = "oak_warm"
            else:
                col = "cedar_base"
            cv.put(x, y_deck + dy, col)

    # Sturdy timber mooring bollards where pier joins the island
    for bx_p in (x0 + length - 1, x0 + length + 4):
        cv.rect(bx_p, y_deck - 5, 3, 6, "ink_plum")
        cv.rect(bx_p + 1, y_deck - 4, 1, 4, "oak_warm")
        cv.put(bx_p + 1, y_deck - 4, "sand_highlight")

    # 4. Crisp Lantern Post at pier tip (left end facing the lake, clean height below shoreline)
    lx = x0 + 5
    for dy in range(1, 15):
        cv.put(lx, y_deck - dy, "bark_dark")
        cv.put(lx + 1, y_deck - dy, "cedar_base")
    for dx in range(-4, 3):
        cv.put(lx + dx, y_deck - 13, "bark_dark")
    cv.rect(lx - 4, y_deck - 12, 4, 5, "ink_plum")
    cv.rect(lx - 3, y_deck - 11, 2, 3, "honey_glow")
    cv.put(lx - 3, y_deck - 9, "amber_gold")

    # Cozy woven fishing basket on the pier
    bx = x0 + 42
    cv.rect(bx, y_deck - 6, 8, 6, "ink_plum")
    cv.rect(bx + 1, y_deck - 5, 6, 4, "oak_warm")
    cv.put(bx + 2, y_deck - 4, "cedar_base")
    cv.put(bx + 5, y_deck - 4, "cedar_base")
    cv.rect(bx + 1, y_deck - 6, 6, 1, "sand_highlight")


def generate_mist_plane(y_center: int, band_h: int, peak_alpha: int, seed: int) -> Image.Image:
    """Seamless horizontal-tileable silky 4-tier translucent valley mist."""
    img = Image.new("RGBA", (W, H), TRANSPARENT)
    px = img.load()
    foam = C["water_foam"]
    cream = C["cream_paper"]
    for y in range(max(0, y_center - band_h), min(H, y_center + band_h)):
        v = 1.0 - abs(y - y_center) / max(1, band_h)
        bell = math.sin(v * math.pi * 0.5) ** 1.35
        for x in range(W):
            ang = (x / W) * math.tau
            wave = (
                0.56
                + 0.24 * math.sin(ang * 2.0 + seed)
                + 0.14 * math.sin(ang * 5.0 - seed * 1.4 + y * 0.08)
                + 0.06 * math.cos(ang * 8.0 + y * 0.14)
            )
            a = int(peak_alpha * bell * max(0.0, min(1.0, wave)))
            qa = (a // 14) * 14
            if qa > 0:
                col = cream if bell > 0.62 else foam
                px[x, y] = (col[0], col[1], col[2], min(195, qa))
    return img


def build_layer1_far_peaks() -> Image.Image:
    """Layer 1: Asymmetrical misty far mountain peaks (open center-left -> towering right peak)."""
    cv = Canvas(W, H)
    rng = random.Random(202601)

    def far_ridge(x: int) -> int:
        left_peak = 36.0 * math.exp(-((x - 56.0) / 62.0) ** 2)
        mid_dip = 14.0 * math.exp(-((x - 196.0) / 72.0) ** 2)
        right_soar = 66.0 * math.exp(-((x - 376.0) / 76.0) ** 2)
        return int(round(134.0 - max(left_peak, mid_dip, right_soar)))

    for x in range(W):
        base_y = far_ridge(x)
        spire = 3.2 * max(0.0, math.sin(x * 0.42) * math.cos(x * 0.17))
        crown = 1.6 * abs(math.sin(x * 0.26 + 0.5))
        y_top = max(56, int(round(base_y - spire - crown)))
        shade = math.sin(x * 0.32) + 0.4 * math.cos(x * 0.85)
        for y in range(y_top, WATER_Y + 2):
            d = y - y_top
            if d <= 2 or (d <= 4 and shade > 0.55):
                col = "sand_highlight"
            elif d <= 14:
                col = "muted_stone" if shade > -0.25 else "denim_cozy"
            else:
                col = "denim_cozy" if shade < 0.4 else "river_deep"
            cv.put(x, y, col)

    # Distant mountain pine tufts
    for px_i in range(10, W - 10, 12):
        py = far_ridge(px_i) + rng.randint(4, 10)
        _draw_pine(cv, px_i, min(WATER_Y, py + 8), rng.randint(9, 15), 3, rng, pal3=("river_deep", "denim_cozy", "muted_stone"))
    return cv.to_image()


def build_layer3_upper_village() -> Image.Image:
    """Layer 3: Midground autumn hillside slopes, Maple Vale Bell Tower, terraced cottages & back forest."""
    cv = Canvas(W, H)
    rng = random.Random(202603)

    def mid_hill(x: int) -> int:
        left_hill = 20.0 * math.exp(-((x - 58.0) / 64.0) ** 2)
        center_low = 8.0 * math.exp(-((x - 210.0) / 70.0) ** 2)
        right_village = 52.0 * math.exp(-((x - 365.0) / 86.0) ** 2)
        return int(round(142.0 - max(left_hill, center_low, right_village)))

    # Warm wooded hillside fill
    for x in range(W):
        y0 = mid_hill(x)
        for y in range(y0, WATER_Y + 2):
            d = y - y0
            if d < 5:
                col = "cedar_base" if (x + y) % 2 == 0 else "oak_warm"
            else:
                col = "bark_dark" if (x + y) % 2 == 0 else "cedar_base"
            cv.put(x, y, col)

    # Back pine & feathery maple canopy across the full valley ridge
    for px_i in range(8, W - 8, 11):
        py = mid_hill(px_i) + rng.randint(3, 9)
        if 155 < px_i < 255:
            # Keep center valley lower so open sky & misty mountains breathe!
            _draw_feathery_crown(cv, px_i, py + 4, rng.randint(6, 9), rng.randint(4, 6), PALS[(px_i // 11) % 4], rng)
        else:
            ph = rng.randint(14, 22) if px_i < 155 else rng.randint(18, 28)
            _draw_pine(cv, px_i, min(WATER_Y - 2, py + 8), ph, rng.randint(4, 5), rng, pal3=("deep_slate", "moss_shadow", "pine_base"))

    for i, tx in enumerate(range(12, W - 12, 13)):
        ty = mid_hill(tx) + rng.randint(-1, 4)
        rx = rng.randint(6, 9) if tx < 250 else rng.randint(8, 12)
        ry = rng.randint(5, 6) if tx < 250 else rng.randint(6, 8)
        _draw_feathery_crown(cv, tx, ty, rx, ry, PALS[(i * 3 + 1) % 4], rng)

    # Left hillside cozy woodland cottage tucked clearly beside the stone bridge
    draw_detailed_chalet(cv, 44, 114, 28, 17, 9, "plaster", rng, lantern_side="right")
    _draw_feathery_crown(cv, 32, 126, 9, 6, PAL_CRIMSON, rng)
    _draw_feathery_crown(cv, 78, 127, 9, 6, PAL_GOLDEN, rng)

    # Iconic Maple Vale Right Tiered Hillside Village (expanded & super detailed!)
    # Tier 3 (Top): Maple Vale Hilltop Bell Tower!
    draw_detailed_chalet(cv, 368, 76, 16, 24, 16, "tower", rng)
    _draw_feathery_crown(cv, 358, 96, 10, 7, PAL_GOLDEN, rng)
    _draw_feathery_crown(cv, 390, 95, 11, 7, PAL_BURNT, rng)

    # Tier 2 (Mid-Upper): Two Half-Timber Plaster Cottages with flower boxes & mossy terracotta roofs
    draw_detailed_chalet(cv, 316, 95, 30, 17, 10, "plaster", rng, lantern_side="left")
    _draw_feathery_crown(cv, 306, 108, 10, 7, PAL_CRIMSON, rng)
    _draw_feathery_crown(cv, 350, 107, 10, 7, PAL_GOLDEN, rng)

    draw_detailed_chalet(cv, 384, 102, 28, 16, 9, "plaster", rng)
    _draw_feathery_crown(cv, 418, 112, 11, 8, PAL_CRIMSON, rng)

    # Tier 1.5 (Mid-Lower right slope): Smaller cozy baker's cottage
    draw_detailed_chalet(cv, 272, 112, 24, 14, 8, "plaster", rng)
    _draw_feathery_crown(cv, 264, 122, 9, 6, PAL_BURNT, rng)
    _draw_feathery_crown(cv, 299, 121, 9, 6, PAL_GOLDEN, rng)
    return cv.to_image()


def build_layer5_lakeside_shore() -> Image.Image:
    """Layer 5: Lakeside stone promenade, hero Timber Lodges, Stone Bridge, Cedar Pier & Grand Maples."""
    cv = Canvas(W, H)
    rng = random.Random(202605)

    # Rich autumn lakeside foliage ribbon behind promenade
    for i, tx in enumerate(range(14, W - 14, 16)):
        if 145 < tx < 252:
            # Center lake vista stays serene & open with low distant foliage
            _draw_feathery_crown(cv, tx, 144 + rng.randint(-2, 2), rng.randint(6, 9), rng.randint(4, 6), PALS[(i * 3) % 4], rng)
        else:
            _draw_feathery_crown(cv, tx, 138 + rng.randint(-3, 2), rng.randint(9, 12), rng.randint(6, 8), PALS[(i * 5 + 2) % 4], rng)

    # Backlit sunlit pines punctuating the shoreline
    for px_i in (18, 118, 258, 396):
        _draw_pine(cv, px_i, WATER_Y - 1, rng.randint(24, 34), 6, rng, backlit_rim="amber_gold")

    # Left side: Grand Bezier Maple Tree + Cozy Stone Arch Bridge! (leaves cottage visible!)
    draw_grand_maple(cv, 22, WATER_Y - 2, 34, PAL_CRIMSON, rng, lean=-2)
    draw_grand_maple(cv, 134, WATER_Y - 2, 28, PAL_GOLDEN, rng, lean=-3)
    draw_stone_bridge(cv, 66, WATER_Y, span=46)

    # Right waterfront hero buildings (matching authentic Maple Vale silhouette!)
    # 1. Center-right modest waterfront timber cabin
    draw_detailed_chalet(cv, 276, 130, 32, 20, 9, "timber", rng, porch=True, lantern_side="left")
    # 2. Hero 2-story Lakeside Timber Lodge + cozy plaster annex
    draw_detailed_chalet(cv, 370, 132, 22, 18, 8, "plaster", rng)
    draw_detailed_chalet(cv, 322, 123, 44, 27, 11, "timber", rng, porch=True, lantern_side="right")

    # Lush shoreline maple clusters tucking the cottages naturally into the landscape
    draw_grand_maple(cv, 314, WATER_Y - 1, 24, PAL_CRIMSON, rng, lean=-4)
    draw_grand_maple(cv, 412, WATER_Y - 1, 36, PAL_BURNT, rng, lean=-5)
    _draw_feathery_crown(cv, 14, 144, 11, 7, PAL_BURNT, rng)
    _draw_feathery_crown(cv, 112, 145, 9, 6, PAL_CRIMSON, rng)
    _draw_feathery_crown(cv, 266, 144, 9, 6, PAL_GOLDEN, rng)

    # Authentic Maple Vale weathered stone waterfront promenade (Deer & Fox roam right here!)
    for x in range(0, W):
        # Leave natural recessed cove opening in center for lake inlet
        if 158 < x < 248:
            cv.put(x, WATER_Y - 1, "moss_shadow" if x % 2 == 0 else "pine_base")
            cv.put(x, WATER_Y, "water_foam" if x % 3 != 0 else "river_shallow")
            continue
        cv.put(x, WATER_Y - 3, "sage_leaf" if (x % 4 == 0) else "pine_base")
        cv.put(x, WATER_Y - 2, "cedar_base" if (x % 3 == 0) else "muted_stone")
        cv.put(x, WATER_Y - 1, "deep_slate" if (x % 2 == 0) else "bark_dark")
        cv.put(x, WATER_Y, "ink_plum")
        # Occasional fallen autumn leaf on promenade
        if (x * 13) % 19 == 0:
            cv.put(x, WATER_Y - 3, "amber_gold" if x % 2 == 0 else "coral_fish")

    # Cozy mossy lakeside stone perch beside the stone bridge (grounded seat for Si Kodock!)
    draw_boulder_w(cv, 53, WATER_Y + 1, 10, 5, rng, moss_top=True, leaves_top=False)
    for fx in range(43, 64):
        if fx % 3 != 0:
            cv.put(fx, WATER_Y + 6, "water_foam")

    # Weathered Cedar Pier jutting out from its Cozy Mossy Mini-Island!
    draw_cedar_pier(cv, 294, WATER_Y + 13, length=62, rng=rng)
    return cv.to_image()


def build_layer6_fg_frame() -> Image.Image:
    """Layer 6: Iconic Maple Vale foreground framing — sweeping right maple arch, tall pines, granite boulders & reeds."""
    cv = Canvas(W, H)
    rng = random.Random(202606)

    # Sweeping right-edge Bezier maple arch (signature Maple Vale framing, lush & cohesive!)
    _draw_bezier_branch(
        cv,
        (W + 6, 86),
        (W - 14, 52),
        (W - 44, 34),
        7.5,
        2.2,
        "ink_plum",
        "bark_dark",
        "cedar_base",
        steps=28,
    )
    _draw_bezier_branch(
        cv,
        (W - 22, 48),
        (W - 56, 28),
        (W - 90, 20),
        3.6,
        1.2,
        "ink_plum",
        "bark_dark",
        "oak_warm",
        steps=22,
    )
    for cx, cy, rx, ry, pal in [
        (W - 10, 62, 18, 11, PAL_BURNT),
        (W - 20, 38, 22, 12, PAL_CRIMSON),
        (W - 46, 24, 20, 11, PAL_GOLDEN),
        (W - 76, 18, 18, 9, PAL_BURNT),
        (W - 34, 48, 15, 9, PAL_CRIMSON),
    ]:
        _draw_feathery_crown(cv, cx, cy, rx, ry, pal, rng)

    # Balancing lighter top-left overhanging maple limb (keeps upper-center sky 100% open!)
    _draw_bezier_branch(
        cv,
        (-4, 46),
        (18, 26),
        (48, 14),
        5.5,
        1.4,
        "ink_plum",
        "bark_dark",
        "cedar_base",
        steps=22,
    )
    for cx, cy, rx, ry, pal in [
        (10, 22, 20, 11, PAL_CRIMSON),
        (40, 12, 16, 9, PAL_GOLDEN),
        (6, 40, 14, 8, PAL_BURNT),
    ]:
        _draw_feathery_crown(cv, cx, cy, rx, ry, pal, rng)

    # Bottom-right mossy granite promontory (solid shore for campfire & tall pines!)
    draw_boulder_w(cv, W - 18, H - 5, 28, 14, rng)
    draw_boulder_w(cv, W - 48, H - 4, 22, 11, rng)
    draw_boulder_w(cv, W - 74, H - 1, 16, 9, rng)
    draw_boulder_w(cv, W - 92, H + 2, 12, 7, rng)
    _draw_pine(cv, W - 20, H - 14, 72, 11, rng, pal3=("ink_plum", "moss_shadow", "pine_base"), backlit_rim="honey_glow")
    _draw_pine(cv, W - 42, H - 11, 46, 8, rng, pal3=("ink_plum", "moss_shadow", "pine_base"), backlit_rim="amber_gold")

    # Bottom-left mossy granite bank, autumn bush & cattail reeds
    draw_boulder_w(cv, 16, H - 4, 24, 12, rng)
    draw_boulder_w(cv, 44, H - 1, 18, 9, rng)
    draw_boulder_w(cv, 64, H + 3, 12, 6, rng)
    _draw_feathery_crown(cv, 14, H - 16, 16, 9, PAL_BURNT, rng)
    for rx in (36, 41, 52, 57, W - 88, W - 82):
        rh = rng.randint(15, 22)
        for dy in range(rh):
            cv.put(rx, H - 4 - dy, "bark_dark" if dy < 4 else ("pine_base" if dy < rh - 4 else "cedar_base"))
        cv.rect(rx - 1, H - 4 - rh, 2, 4, "bark_dark")
    return cv.to_image()


def build_composite_preview(out_dir: Path, layers: list[tuple[str, Image.Image]]) -> None:
    """Render an authentic 2x (880x440) Day preview WITH mirror-lake reflections & real Codock sprites!"""
    comp = Image.new("RGBA", (W, H), C["cream_paper"])
    cpx = comp.load()
    # Clean Codock Day Sky with subtle 16-bit Bayer 2x2 pixel dithering at band borders
    bayer2 = ((0, 2), (3, 1))
    for y in range(WATER_Y):
        for x in range(W):
            if y < 34:
                col = C["river_shallow"]
            elif y < 42:
                t = (y - 34) / 8.0
                col = C["water_foam"] if t > (bayer2[y & 1][x & 1] + 0.5) / 4.0 else C["river_shallow"]
            elif y < 82:
                col = C["water_foam"]
            elif y < 90:
                t = (y - 82) / 8.0
                col = C["cream_paper"] if t > (bayer2[y & 1][x & 1] + 0.5) / 4.0 else C["water_foam"]
            else:
                col = C["cream_paper"]
            cpx[x, y] = col

    # Composite layers 1..5 above waterline first so we can generate the authentic mirror-lake reflection!
    above = comp.copy()
    for name, im in layers:
        if name != "layer6_fg_frame.png":
            above = Image.alpha_composite(above, im)

    # Authentic Maple Vale mirror-lake water + smooth depth gradient + gentle horizontal shimmer (zero seam!)
    apx = above.load()
    w0, w1, w2 = C["river_shallow"], C["river_mid"], C["river_deep"]
    for y in range(WATER_Y, H):
        dy = y - WATER_Y
        t = dy / max(1, H - WATER_Y - 1)
        src_y = max(0, WATER_Y - 2 - int(dy * 0.90))
        wave_dx = int(round(math.sin(dy * 0.42) * (1.2 + t * 0.9)))
        if t < 0.45:
            lt = t / 0.45
            water_base = (
                int(w0[0] + (w1[0] - w0[0]) * lt),
                int(w0[1] + (w1[1] - w0[1]) * lt),
                int(w0[2] + (w1[2] - w0[2]) * lt),
            )
        else:
            lt = (t - 0.45) / 0.55
            water_base = (
                int(w1[0] + (w2[0] - w1[0]) * lt),
                int(w1[1] + (w2[1] - w1[1]) * lt),
                int(w1[2] + (w2[2] - w1[2]) * lt),
            )
        for x in range(W):
            sx = max(0, min(W - 1, x + wave_dx))
            rc = apx[sx, src_y]
            # Blend reflection smoothly all the way to bottom edge
            ref_a = 0.52 * (1.0 - 0.48 * t)
            nr = int(water_base[0] * (1.0 - ref_a) + rc[0] * ref_a)
            ng = int(water_base[1] * (1.0 - ref_a) + rc[1] * ref_a)
            nb = int(water_base[2] * (1.0 - ref_a) + rc[2] * ref_a)
            apx[x, y] = (nr, ng, nb, 255)
            # Crisp waterline foam & delicate surface shimmer dashes
            if dy == 0 and x % 4 != 0:
                apx[x, y] = C["water_foam"]
            elif dy > 4 and dy % 7 == 0 and ((x + dy * 5) % 29) < 3:
                apx[x, y] = (
                    min(255, nr + 22),
                    min(255, ng + 24),
                    min(255, nb + 20),
                    255,
                )

    # Re-blit pier & pilings cleanly over the mirror water (from layer5 below WATER_Y)
    l5 = dict(layers)["layer5_lakeside_shore.png"]
    l5_water = Image.new("RGBA", (W, H), TRANSPARENT)
    l5_water.paste(l5.crop((0, WATER_Y, W, H)), (0, WATER_Y))
    above = Image.alpha_composite(above, l5_water)

    # Paste REAL multi-frame Codock actors at 1:1 native scale!
    root = Path(r"d:\projects\codock\assets\sprites")

    def paste_frame(rel: str, fw: int, fh: int, dx: int, dy: int, flip: bool = False):
        p = root / rel
        if not p.exists():
            print(f"WARN missing sprite: {p}")
            return
        im = Image.open(p).convert("RGBA").crop((0, 0, fw, fh))
        if flip:
            im = im.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
        above.alpha_composite(im, (dx, dy))

    # Drifting clouds
    paste_frame("scenery/scenery_sky_cloud_24x12.png", 24, 12, 74, 24)
    paste_frame("scenery/scenery_sky_cloud_24x12.png", 24, 12, 310, 18)
    # Roaming Wildlife & Si Kodock (1:1 exact game scale, firmly grounded!)
    paste_frame("vfx/wildlife_autumn_deer_20x20.png", 20, 20, 114, WATER_Y - 19, flip=True)
    paste_frame("vfx/wildlife_autumn_fox_16x12.png", 16, 12, 268, WATER_Y - 11)
    paste_frame("vfx/wildlife_autumn_duck_12x10.png", 12, 10, 250, WATER_Y + 26)
    paste_frame("vfx/fx_frog_16x16.png", 16, 16, 45, WATER_Y - 16)

    # 2 Boats + 3 Chibi Anglers + crisp pixel fishing rods & ripples!
    paste_frame("boats/boat_lantern_bob_48x24.png", 48, 24, 184, WATER_Y + 14)
    paste_frame("char/char_angler_idle_32x32.png", 32, 32, 194, WATER_Y - 2)
    paste_frame("boats/boat_cedar_bob_48x24.png", 48, 24, 108, WATER_Y + 24, flip=True)
    paste_frame("char/char_angler_idle_32x32.png", 32, 32, 116, WATER_Y + 8, flip=True)
    paste_frame("char/char_angler_break_32x32.png", 32, 32, 312, WATER_Y - 15)

    # Crisp 1px pixel fishing rods + lines + bobber ripples on both boats
    apx = above.load()
    # Boat 1 (facing left): rod arching left-up -> line into mirror lake
    for i in range(18):
        rx = 205 - i
        ry = WATER_Y + 18 - int(i * 0.72)
        if 0 <= rx < W and 0 <= ry < H:
            apx[rx, ry] = C["bark_dark"] if i < 10 else C["oak_warm"]
    tip_x, tip_y = 205 - 17, WATER_Y + 18 - int(17 * 0.72)
    bob_x, bob_y = tip_x - 10, WATER_Y + 34
    for s in range(36):
        u = s / 35.0
        lx = int(round(tip_x + (bob_x - tip_x) * u))
        ly = int(round(tip_y + (bob_y - tip_y) * (u * u * 0.35 + u * 0.65)))
        if 0 <= lx < W and 0 <= ly < H:
            apx[lx, ly] = C["cream_paper"]
    # Coral bobber & tiny foam ripple ring
    apx[bob_x, bob_y] = C["coral_fish"]
    apx[bob_x, bob_y - 1] = C["cream_paper"]
    for dx in (-3, -2, 2, 3):
        apx[bob_x + dx, bob_y + 1] = C["water_foam"]

    # Boat 2 (facing right): rod arching right-up -> line into water
    for i in range(16):
        rx = 139 + i
        ry = WATER_Y + 28 - int(i * 0.70)
        if 0 <= rx < W and 0 <= ry < H:
            apx[rx, ry] = C["bark_dark"] if i < 9 else C["oak_warm"]
    tip2_x, tip2_y = 139 + 15, WATER_Y + 28 - int(15 * 0.70)
    bob2_x, bob2_y = tip2_x + 9, WATER_Y + 42
    for s in range(36):
        u = s / 35.0
        lx = int(round(tip2_x + (bob2_x - tip2_x) * u))
        ly = int(round(tip2_y + (bob2_y - tip2_y) * (u * u * 0.35 + u * 0.65)))
        if 0 <= lx < W and 0 <= ly < H:
            apx[lx, ly] = C["cream_paper"]
    apx[bob2_x, bob2_y] = C["amber_gold"]
    apx[bob2_x, bob2_y - 1] = C["cream_paper"]
    for dx in (-3, -2, 2, 3):
        apx[bob2_x + dx, bob2_y + 1] = C["water_foam"]

    # Layer 6 Foreground Framing + Campfire firmly on the bottom-right granite rocks!
    above = Image.alpha_composite(above, dict(layers)["layer6_fg_frame.png"])
    paste_frame("props/prop_campfire_16x16.png", 16, 16, W - 66, H - 24)

    above.resize((W * 2, H * 2), Image.Resampling.NEAREST).save(out_dir / "preview_maple_expanded_2x.png")
    print("Saved preview_maple_expanded_2x.png (880x440)")


def main():
    out_dir = Path(
        r"C:\Users\LENOVO\.gemini\antigravity\brain\d4d68712-b0f2-4da2-81af-03d68a6dc71a\web_mock_assets\maple_expanded"
    )
    out_dir.mkdir(parents=True, exist_ok=True)

    layers = [
        ("layer1_far_peaks.png", build_layer1_far_peaks()),
        ("layer2_mist_far.png", generate_mist_plane(124, 24, 120, 1)),
        ("layer3_upper_village.png", build_layer3_upper_village()),
        ("layer4_mist_mid.png", generate_mist_plane(146, 18, 108, 4)),
        ("layer5_lakeside_shore.png", build_layer5_lakeside_shore()),
        ("layer6_fg_frame.png", build_layer6_fg_frame()),
    ]
    total = 0.0
    for name, im in layers:
        p = out_dir / name
        im.save(p, optimize=True)
        kb = p.stat().st_size / 1024.0
        total += kb
        print(f"Saved {name}: {kb:.1f} KB")
    print(f"TOTAL 6 LAYERS (440x220): {total:.1f} KB")
    build_composite_preview(out_dir, layers)


if __name__ == "__main__":
    main()
