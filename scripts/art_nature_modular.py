"""Reusable modular pixel-art nature, foliage, rock, waterfall & zen scenery sprites.

Every sprite in this module is self-contained, 100% palette-pure (`Cozy Riverbank 24`),
strictly binary alpha (`0` or `255`), and designed to be reused across multiple biomes
(Bamboo Mist Gorge, Alpine Spring, Sakura Pond, Misty Swamp, Autumn Gorge, etc.).
"""

from __future__ import annotations
import math
from typing import List
from palette import C, Canvas, assemble_strip


# =============================================================================
# SHARED LOW-LEVEL PIXEL HELPERS (Zero checkerboard noise, crisp 16-bit shading)
# =============================================================================

def _draw_bamboo_culm(
    cv: Canvas,
    base_x: int,
    top_y: int,
    bot_y: int,
    width: int,
    lean: float,
    style: str = "mid",
    node_phase: int = 0,
    sunlit_left: bool = False,
) -> None:
    """Draw a tall segmented bamboo culm with natural lean, crisp nodes, and optional sunlit rim."""
    if style == "deep":
        c_out, c_dark, c_mid, c_hi, c_node = (
            "ink_plum", "moss_shadow", "moss_shadow", "pine_base", "ink_plum"
        )
    elif style == "mid":
        c_out, c_dark, c_mid, c_hi, c_node = (
            "ink_plum", "moss_shadow", "pine_base", "sage_leaf", "ink_plum"
        )
    else:  # front
        c_out, c_dark, c_mid, c_hi, c_node = (
            "ink_plum", "pine_base", "sage_leaf", "sprout_tip", "moss_shadow"
        )

    seg_h = 9 if width >= 4 else 8
    span = max(1, bot_y - top_y)
    for y in range(top_y, bot_y + 1):
        frac = (bot_y - y) / span
        cx = int(round(base_x + lean * (frac ** 1.35)))
        is_node = ((bot_y - y + node_phase) % seg_h == 0) and (y > top_y + 2)
        half = width // 2
        left = cx - half
        right = left + width - 1

        if style != "deep":
            cv.put(left - 1, y, c_out)
            cv.put(right + 1, y, c_out)

        for xx in range(left, right + 1):
            if is_node:
                col = c_node
            elif xx == left:
                col = "sprout_tip" if (sunlit_left and style == "mid") else (
                    "honey_glow" if (sunlit_left and style == "front" and y < top_y + span // 2) else c_hi
                )
            elif xx == right:
                col = c_dark
            else:
                col = "sage_leaf" if (sunlit_left and style == "mid" and width >= 4 and xx == left + 1) else c_mid
            cv.put(xx, y, col)

        if is_node and style != "deep":
            collar = "sprout_tip" if (sunlit_left or style == "front") else "sage_leaf"
            cv.put(left, y - 1, collar)
            if width >= 4:
                cv.put(left + 1, y - 1, c_hi)


def _draw_bamboo_frond(
    cv: Canvas,
    cx: int,
    cy: int,
    dir_x: int,
    tier: str = "front",
    sunlit: bool = False,
) -> None:
    """Hand-crafted 16-bit drooping bamboo leaf frond."""
    if tier == "back":
        c_sh, c_mid, c_hi = "moss_shadow", "pine_base", "sage_leaf"
    elif sunlit:
        c_sh, c_mid, c_hi = "sage_leaf", "sprout_tip", "honey_glow"
    else:
        c_sh, c_mid, c_hi = "pine_base", "sage_leaf", "sprout_tip"

    leaves = [
        [(0, 0), (1, -1), (2, -2), (3, -2), (4, -2), (5, -1), (6, 0)],
        [(0, 0), (1, 0), (2, 0), (3, 1), (4, 1), (5, 2), (6, 3)],
        [(0, 1), (1, 1), (2, 2), (2, 3), (3, 4), (4, 5)],
        [(-1, 0), (-2, 0), (-3, 1), (-4, 2)],
    ]
    pts = set()
    for sp in leaves:
        n = len(sp)
        for i, (dx, dy) in enumerate(sp):
            px = cx + dx * dir_x
            py = cy + dy
            col = c_sh if i == 0 else (c_hi if i >= n - 2 else c_mid)
            cv.put(px, py, col)
            pts.add((px, py))
            if 1 <= i <= n - 3:
                cv.put(px, py + 1, c_sh)
                pts.add((px, py + 1))

    for (px, py) in list(pts):
        for ox, oy in ((0, -1), (0, 1), (dir_x, 0)):
            nx, ny = px + ox, py + oy
            if (nx, ny) not in pts and cv.in_bounds(nx, ny):
                if cv.get(nx, ny)[3] == 0:
                    cv.put(nx, ny, "ink_plum")


def _draw_mossy_boulder(
    cv: Canvas,
    cx: int,
    cy: int,
    rx: int,
    ry: int,
    moss_top: bool = True,
    flat_top: bool = False,
) -> None:
    """Smooth 16-bit shaded boulder with lush moss cap and optional flat top ledge."""
    for yy in range(cy - ry, cy + ry + 1):
        for xx in range(cx - rx, cx + rx + 1):
            ny = (yy - cy) / max(1, ry)
            if flat_top and ny < -0.56:
                continue
            d = ((xx - cx) / max(1, rx)) ** 2 + ny ** 2
            if d <= 1.0:
                is_edge = d > 0.78 or (flat_top and yy == cy - int(ry * 0.56))
                if is_edge:
                    col = "ink_plum"
                elif moss_top and yy <= cy - int(ry * 0.20):
                    if yy <= cy - int(ry * 0.44) and xx < cx + 1:
                        col = "sprout_tip"
                    elif xx <= cx + 3:
                        col = "sage_leaf"
                    else:
                        col = "pine_base"
                elif xx < cx - 1 and yy < cy + 1:
                    col = "muted_stone"
                else:
                    col = "deep_slate"
                cv.put(xx, yy, col)


def _draw_fern_blades(cv: Canvas, cx: int, cy: int, sway: int = 0, big: bool = True) -> None:
    """Lush arching woodland fern with subtle wind sway."""
    if not big:
        blades = [
            [(0, 0), (-1, -1), (-2 + sway, -2), (-4 + sway, -2)],
            [(0, 0), (0, -1), (0 + sway, -3), (1 + sway, -4)],
            [(0, 0), (1, -1), (2 + sway, -2), (4 + sway, -1)],
        ]
    else:
        blades = [
            [(0, 0), (-1, -1), (-2, -2), (-4 + sway, -3), (-6 + sway, -3), (-7 + sway, -2)],
            [(0, 0), (-1, -1), (-2, -3), (-3 + sway, -5), (-5 + sway, -6)],
            [(0, 0), (0, -1), (0, -3), (1 + sway, -5), (1 + sway, -7)],
            [(0, 0), (1, -1), (2, -2), (4 + sway, -4), (6 + sway, -3), (7 + sway, -2)],
            [(0, 0), (1, 0), (3, -1), (5 + sway, -1)],
            [(0, 0), (-1, 0), (-3, -1), (-5 + sway, -1)],
        ]
    for b in blades:
        n = len(b)
        for i, (dx, dy) in enumerate(b):
            px, py = cx + dx, cy + dy
            col = "moss_shadow" if i == 0 else ("sprout_tip" if i >= n - 2 else ("sage_leaf" if i >= 2 else "pine_base"))
            cv.put(px, py, col)
            if i == n - 1 and cv.in_bounds(px, py - 1) and cv.get(px, py - 1)[3] == 0:
                cv.put(px, py - 1, "ink_plum")


def _draw_wildflower(cv: Canvas, cx: int, cy: int, petal: str) -> None:
    cv.put(cx, cy + 1, "pine_base")
    cv.put(cx, cy + 2, "moss_shadow")
    cv.put(cx - 1, cy, petal)
    cv.put(cx + 1, cy, petal)
    cv.put(cx, cy - 1, petal)
    cv.put(cx, cy, "honey_glow")


# =============================================================================
# 1. REUSABLE ANIMATED WATERFALL CLIFF (44x38, 4 frames @ 6 FPS)
# =============================================================================

def make_scenery_waterfall_cliff() -> Canvas:
    """Reusable mossy limestone gorge cliff with smooth 4-frame cascading waterfall & plunge foam."""
    frames: List[Canvas] = []
    for f in range(4):
        c = Canvas(44, 38)
        # Mossy cliff shoulders framing the waterfall (left x=2..13, right x=31..41)
        for x in range(2, 42):
            ledge = 4 + int(math.sin(x * 0.22) * 1.2)
            if x < 9:
                ledge += (9 - x) // 2
            elif x > 34:
                ledge += (x - 34)
            for y in range(max(2, ledge), 35):
                if y < ledge + 3:
                    col = "sprout_tip" if (y == ledge and x < 24) else ("sage_leaf" if y == ledge + 1 else "pine_base")
                elif x < 12 or x > 31:
                    col = "muted_stone" if (x < 10 and y < 22) else "deep_slate"
                else:
                    col = "deep_slate"
                c.put(x, y, col)

        # Crisp dark outline along top & outer cliff edges
        for x in range(2, 42):
            for y in range(1, 35):
                if c.get(x, y)[3] == 0:
                    continue
                if c.get(x, y - 1)[3] == 0:
                    c.put(x, y - 1, "ink_plum")
                    break

        # Animated 4-frame cascading waterfall ribbons (x=11..31, y=5..34)
        wf_x0, wf_x1 = 11, 31
        scroll = f * 2
        for y in range(5, 34):
            c.put(wf_x0 - 1, y, "ink_plum")
            c.put(wf_x1 + 1, y, "ink_plum")
            for x in range(wf_x0, wf_x1 + 1):
                rel = x - wf_x0
                ys = y - scroll
                ribbon_foam = (
                    rel in (1, 2, 7, 13, 18, 19)
                    or (rel in (4, 10, 15) and ((ys + rel) % 8 < 4))
                    or y <= 6
                )
                deep_streak = rel in (5, 11, 16) and ((ys + rel * 2) % 8 < 4)
                if ribbon_foam:
                    col = "water_foam"
                elif deep_streak:
                    col = "river_mid"
                else:
                    col = "river_shallow"
                c.put(x, y, col)

        # Lush overhanging grass/ferns at cliff top + mossy boulders at waterfall base
        _draw_fern_blades(c, 8, 5, sway=(f % 2), big=False)
        _draw_fern_blades(c, 35, 7, sway=-(f % 2), big=False)
        _draw_mossy_boulder(c, 7, 33, 5, 4, moss_top=True)
        _draw_mossy_boulder(c, 36, 33, 5, 3, moss_top=True)

        # Animated bubbling plunge foam cloud at base of waterfall (y=32..37)
        pulse = 1 if f in (1, 2) else 0
        for dx in range(-12 - pulse, 13 + pulse):
            for dy in range(-2, 4):
                dist = (dx / (12.0 + pulse)) ** 2 + (dy / 3.4) ** 2
                if dist <= 1.0:
                    px, py = 21 + dx, 34 + dy
                    if dist < 0.58 or ((dx + f) % 5 == 0 and dy <= 1):
                        col = "water_foam"
                    else:
                        col = "river_shallow"
                    c.put(px, py, col)

        # Spray droplets popping near plunge pool
        spray = [(12 + (f % 2), 30 - (f % 2)), (30 - (f % 2), 31 - ((f + 1) % 2)), (21, 31 - (f % 2))]
        for sx, sy in spray:
            c.put(sx, sy, "water_foam")

        frames.append(c)
    return assemble_strip(frames)


# =============================================================================
# 2. REUSABLE DEEP BAMBOO GROVE BACKDROP (48x54, 1 frame)
# =============================================================================

def make_scenery_bamboo_grove_back() -> Canvas:
    """Reusable deep-shadow bamboo forest thicket for Layer 2 (sits behind Mist Plane 2!)."""
    c = Canvas(48, 54)
    # Organic undulating dense forest interior
    for x in range(2, 46):
        u = (x - 2) / 44.0
        ty = 4 + int(((u - 0.36) ** 2) * 26) + int(math.sin(x * 0.42) * 1.6)
        for y in range(max(2, ty), 52):
            if y < ty + 4:
                col = "pine_base"
            elif y < 38:
                col = "moss_shadow"
            else:
                col = "pine_base" if y > 45 else "moss_shadow"
            c.put(x, y, col)

    # Silhouette background bamboo culms inside the shaded grove
    for bx, ty, lean, ph in [
        (8, 3, -1.5, 1),
        (16, 2, 1.0, 4),
        (24, 4, -0.5, 2),
        (32, 7, 1.4, 6),
        (40, 11, -1.0, 3),
    ]:
        _draw_bamboo_culm(c, bx, ty, 51, width=2, lean=lean, style="deep", node_phase=ph)

    # Soft shady back bamboo leaf clusters
    for fx, fy, d in [(10, 10, 1), (20, 8, -1), (28, 12, 1), (37, 16, -1)]:
        _draw_bamboo_frond(c, fx, fy, d, tier="back", sunlit=False)

    return c


# =============================================================================
# 3. REUSABLE TALL SWAYING BAMBOO STAND (24x56, 4 frames @ 2 FPS)
# =============================================================================

def make_scenery_bamboo_tall() -> Canvas:
    """Reusable tall slender 2-culm bamboo stand with sunlit rim & gentle 4-frame wind sway."""
    frames: List[Canvas] = []
    sway_offsets = [0.0, 1.0, 0.5, -0.8]
    for f, sw in enumerate(sway_offsets):
        c = Canvas(24, 56)
        # Taller primary stalk + companion stalk of staggered height
        _draw_bamboo_culm(c, 8, 2, 54, width=4, lean=-1.0 + sw, style="mid", node_phase=2, sunlit_left=True)
        _draw_bamboo_culm(c, 17, 9, 54, width=3, lean=1.2 + sw * 0.8, style="mid", node_phase=5, sunlit_left=True)

        # Graceful drooping fronds swaying smoothly with culm top
        sx = int(round(sw))
        _draw_bamboo_frond(c, 9 + sx, 11, 1, tier="front", sunlit=True)
        _draw_bamboo_frond(c, 7 + sx, 22, -1, tier="front", sunlit=False)
        _draw_bamboo_frond(c, 16 + sx, 16, -1, tier="front", sunlit=True)
        _draw_bamboo_frond(c, 18 + sx, 28, 1, tier="front", sunlit=False)

        # Lush little moss/grass root cushion at base of stalks
        for dx in range(-4, 15):
            px = 6 + dx
            if 1 <= px < 23:
                c.put(px, 54, "moss_shadow")
                if dx % 3 != 0:
                    c.put(px, 53, "pine_base")
                if dx in (-2, 2, 7, 11):
                    c.put(px, 52, "sage_leaf")
        frames.append(c)
    return assemble_strip(frames)


# =============================================================================
# 4. REUSABLE TOWERING FOREGROUND FRAME BAMBOO (16x78, 2 frames @ 1.5 FPS)
# =============================================================================

def make_scenery_bamboo_frame() -> Canvas:
    """Reusable towering foreground edge-framing bamboo culm (can be flipped horizontally for right edge!)."""
    frames: List[Canvas] = []
    for f in range(2):
        c = Canvas(16, 78)
        sw = 0.0 if f == 0 else 0.9
        _draw_bamboo_culm(c, 5, 1, 76, width=4, lean=0.8 + sw, style="front", node_phase=3, sunlit_left=True)
        sx = 1 if f == 1 else 0
        _draw_bamboo_frond(c, 8 + sx, 13, 1, tier="front", sunlit=True)
        _draw_bamboo_frond(c, 7 + sx, 33, 1, tier="front", sunlit=True)
        _draw_bamboo_frond(c, 7, 54, 1, tier="front", sunlit=False)
        frames.append(c)
    return assemble_strip(frames)


# =============================================================================
# 5. REUSABLE ANIMATED DIAGONAL JADE RIVER STREAM (76x32, 4 frames @ 4 FPS)
# =============================================================================

def make_scenery_jade_stream() -> Canvas:
    """Reusable 4-frame animated diagonal whitewater current sweeping from plunge pool to front-left."""
    frames: List[Canvas] = []
    for f in range(4):
        c = Canvas(76, 32)
        for y in range(0, 31):
            t_y = y / 31.0
            stream_cx = 60.0 - t_y * 44.0
            stream_hw = 9.5 + t_y * 7.0
            for x in range(0, 76):
                dist = abs(x - stream_cx)
                if dist > stream_hw:
                    continue
                norm = dist / stream_hw
                # Flow moves diagonally DOWN-LEFT with frame index f!
                diag_wave = int(x * 0.55 + y * 0.75 - f * 2.0)
                if norm < 0.22 and (diag_wave % 4 == 0):
                    col = "water_foam"
                elif norm < 0.58:
                    col = "river_shallow" if (diag_wave % 3 != 0) else "river_mid"
                elif norm < 0.84:
                    col = "river_mid"
                else:
                    col = "water_foam" if ((y - f) % 4 == 0) else "river_shallow"
                c.put(x, y, col)

        # Animated diagonal whitewater foam streaks gliding down-left!
        for k in range(3):
            off = (k - 1) * 5
            for step in range(2, 29):
                sy = step
                sx = int(round(60.0 - (step / 31.0) * 44.0 + off))
                if 1 <= sx < 74 and 0 <= sy < 30:
                    if (step - f * 2 + k * 3) % 6 in (0, 1, 2):
                        c.put(sx, sy, "water_foam" if k == 1 else "river_shallow")
        frames.append(c)
    return assemble_strip(frames)


# =============================================================================
# 6. REUSABLE NATURAL FRONT-RIGHT MOSSY ROCK HEADLAND (68x40, 1 frame)
# =============================================================================

def make_scenery_rock_headland() -> Canvas:
    """Reusable natural dockless rocky & grassy river headland with flat boulder perch for decor
    and organically rounded outer-right shoulder so it melts naturally into any desktop workspace."""
    c = Canvas(68, 40)
    # Lush grassy earth mound tapering smoothly on BOTH left AND right outer edges (no boxy cut!)
    for x in range(16, 65):
        if x <= 56:
            top_edge = 12 + int((max(0.0, 56 - x) / 40.0) ** 1.55 * 12)
        else:
            # Curve softly downward on far-right edge (x=57..64) so right silhouette is organic!
            top_edge = 13 + int(((x - 56) / 8.5) ** 1.45 * 14)
        for y in range(top_edge, 39):
            if y == top_edge:
                col = "ink_plum"
            elif y <= top_edge + 2:
                col = "sprout_tip" if x < 42 else "sage_leaf"
            elif y <= top_edge + 6:
                col = "pine_base"
            else:
                col = "moss_shadow"
            c.put(x, y, col)

    # Stepped natural mossy river boulders (flat-topped perch at x=16..46, y=19..24 for Coffee/Bonsai!)
    _draw_mossy_boulder(c, 30, 26, 16, 10, moss_top=True, flat_top=True)
    _draw_mossy_boulder(c, 50, 26, 13, 10, moss_top=True, flat_top=True)
    _draw_mossy_boulder(c, 13, 32, 9, 5, moss_top=True, flat_top=False)
    # Smooth wet pebbles & rounded outer-right boulder shoulder at waterline
    _draw_mossy_boulder(c, 24, 35, 5, 3, moss_top=False)
    _draw_mossy_boulder(c, 42, 35, 6, 3, moss_top=True)
    _draw_mossy_boulder(c, 58, 34, 7, 4, moss_top=True)

    # Crisp gentle water foam lapping against front-left stones
    for fx, fy in [(4, 34), (5, 35), (6, 35), (8, 36), (10, 36), (17, 37), (19, 37), (29, 37), (36, 37)]:
        c.put(fx, fy, "water_foam" if fx % 2 == 0 else "river_shallow")

    # Lush rimbun ferns, grass blades & tiny wildflowers nestled between stones!
    _draw_fern_blades(c, 17, 28, sway=0, big=False)
    _draw_fern_blades(c, 41, 22, sway=0, big=True)
    _draw_fern_blades(c, 60, 28, sway=0, big=False)
    for gx, gy in [(21, 32), (23, 33), (45, 32), (48, 31), (53, 33), (11, 29)]:
        c.put(gx, gy, "pine_base")
        c.put(gx, gy - 1, "sage_leaf")
        c.put(gx - 1, gy - 2, "sprout_tip")
        c.put(gx + 1, gy - 2, "sage_leaf")

    _draw_wildflower(c, 16, 26, "cream_paper")
    _draw_wildflower(c, 43, 20, "coral_fish")
    _draw_wildflower(c, 56, 30, "cream_paper")

    return c


# =============================================================================
# 7. REUSABLE FRONT-LEFT STEPPED MOSSY BOULDERS & WILDFLOWERS (28x18, 1 frame)
# =============================================================================

def make_scenery_rock_bank_left() -> Canvas:
    """Reusable organic front-left stepped mossy river boulders, grass & wildflowers (perch for Si Kodock!)."""
    c = Canvas(28, 18)
    # Stepped natural mossy boulders tapering softly down to bottom-left & shallow water edge
    _draw_mossy_boulder(c, 10, 9, 8, 6, moss_top=True, flat_top=True)
    _draw_mossy_boulder(c, 5, 13, 5, 4, moss_top=True)
    _draw_mossy_boulder(c, 17, 13, 6, 4, moss_top=True)
    _draw_mossy_boulder(c, 22, 15, 4, 2, moss_top=True)

    # Soft grass blades & delicate wildflowers softening outer-left silhouette
    _draw_fern_blades(c, 4, 8, sway=0, big=False)
    _draw_fern_blades(c, 16, 9, sway=0, big=False)
    for gx, gy in [(2, 12), (9, 6), (13, 7), (19, 11)]:
        c.put(gx, gy, "pine_base")
        c.put(gx, gy - 1, "sage_leaf")
    _draw_wildflower(c, 5, 7, "cream_paper")
    _draw_wildflower(c, 14, 7, "coral_fish")
    _draw_wildflower(c, 19, 12, "cream_paper")
    return c


# =============================================================================
# 8. REUSABLE LUSH WOODLAND FERN CLUMP (16x12, 2 frames @ 2 FPS)
# =============================================================================

def make_scenery_fern_clump() -> Canvas:
    """Reusable gently swaying woodland fern clump for lush forest floor & rocky banks."""
    frames: List[Canvas] = []
    for f in range(2):
        c = Canvas(16, 12)
        _draw_fern_blades(c, 8, 10, sway=f, big=True)
        # Soft dark moss root shadow
        for dx in range(-3, 4):
            c.put(8 + dx, 11, "moss_shadow")
        frames.append(c)
    return assemble_strip(frames)


# =============================================================================
# 9. REUSABLE RIMBUN SHORELINE GRASS & WILDFLOWER UNDERGROWTH (24x12, 2 frames @ 2 FPS)
# =============================================================================

def make_scenery_grass_undergrowth() -> Canvas:
    """Reusable dense 'rimbun' forest grass tuft with moss cushion & tiny wildflowers."""
    frames: List[Canvas] = []
    for f in range(2):
        c = Canvas(24, 12)
        sw = 1 if f == 1 else 0
        # Soft lush moss cushion base
        for dx in range(2, 22):
            c.put(dx, 10, "moss_shadow")
            c.put(dx, 9, "pine_base" if dx % 3 != 0 else "moss_shadow")
            if 4 <= dx <= 19:
                c.put(dx, 8, "sage_leaf" if dx % 2 == 0 else "pine_base")

        # Dense layered grass blades curving naturally left & right
        blades = [
            (3, -1, 4), (5, -1, 6), (7, 0, 5), (9, -1, 7),
            (11, 0, 6), (13, 1, 7), (15, 0, 5), (17, 1, 6),
            (19, 1, 5), (21, 1, 4),
        ]
        for bx, lean, bh in blades:
            for s in range(bh):
                px = bx + (lean if s >= bh - 2 else 0) + (sw if s >= bh - 1 else 0)
                py = 9 - s
                if s == 0:
                    col = "moss_shadow"
                elif s < bh - 2:
                    col = "pine_base"
                elif s == bh - 2:
                    col = "sage_leaf"
                else:
                    col = "sprout_tip"
                c.put(px, py, col)
                if s == bh - 1 and c.in_bounds(px, py - 1) and c.get(px, py - 1)[3] == 0:
                    c.put(px, py - 1, "ink_plum")

        # Tiny cozy wildflower blossom tucked into the lush grass
        _draw_wildflower(c, 7 + sw, 6, "cream_paper")
        _draw_wildflower(c, 17 + sw, 7, "coral_fish")
        frames.append(c)
    return assemble_strip(frames)


# =============================================================================
# 10. REUSABLE FLOATING LILY PADS & LOTUS BUD (20x10, 2 frames @ 1.5 FPS)
# =============================================================================

def make_scenery_lily_pad() -> Canvas:
    """Reusable gently bobbing emerald lily pads with a tiny cream-pink lotus bud."""
    frames: List[Canvas] = []
    for f in range(2):
        c = Canvas(20, 10)
        dy = f  # 1px gentle bob
        # Main lily pad with lotus bud (right-center)
        cx, cy, rx = 12, 5 + dy, 4
        for dx in range(-rx, rx + 1):
            for ddy in (-1, 0, 1):
                if abs(dx) == rx and ddy != 0:
                    continue
                if ddy == 0 and dx == rx:
                    continue  # classic lily-pad notch
                col = "moss_shadow" if ddy == 1 else ("sprout_tip" if dx < 0 and ddy == -1 else ("sage_leaf" if ddy <= 0 else "pine_base"))
                c.put(cx + dx, cy + ddy, col)
        for dx in range(-rx + 1, rx):
            c.put(cx + dx, cy + 2, "river_deep")
        # Cute lotus bud
        c.put(cx - 1, cy - 2, "soft_berry")
        c.put(cx + 1, cy - 2, "soft_berry")
        c.put(cx, cy - 2, "cream_paper")
        c.put(cx, cy - 3, "cream_paper")
        c.put(cx, cy - 4, "ink_plum")

        # Companion smaller lily pad (left-bottom)
        cx2, cy2, rx2 = 4, 7 - dy, 3
        for dx in range(-rx2, rx2 + 1):
            for ddy in (-1, 0, 1):
                if abs(dx) == rx2 and ddy != 0:
                    continue
                if ddy == 0 and dx == -rx2:
                    continue
                col = "moss_shadow" if ddy == 1 else ("sprout_tip" if dx < 0 and ddy == -1 else "sage_leaf")
                c.put(cx2 + dx, cy2 + ddy, col)
        frames.append(c)
    return assemble_strip(frames)


# =============================================================================
# 11. REUSABLE YOUNG BAMBOO SHOOT & PEBBLES (12x10, 1 frame)
# =============================================================================

def make_scenery_bamboo_shoot() -> Canvas:
    """Reusable tender conical bamboo shoot + tiny mossy river pebble."""
    c = Canvas(12, 10)
    rows = [
        (0, 0, "sprout_tip"),
        (-1, 1, "sage_leaf"),
        (-1, 1, "oak_warm"),
        (-2, 2, "cedar_base"),
        (-2, 2, "bark_dark"),
    ]
    cx, bot_y = 5, 8
    h = len(rows)
    for idx, (dx0, dx1, col) in enumerate(rows):
        y = bot_y - (h - 1 - idx)
        c.put(cx + dx0 - 1, y, "ink_plum")
        c.put(cx + dx1 + 1, y, "ink_plum")
        for xx in range(cx + dx0, cx + dx1 + 1):
            c.put(xx, y, "sand_highlight" if (idx == 2 and xx == cx) else col)
    c.put(cx, bot_y - h, "ink_plum")
    # Small mossy pebble & grass sprig beside shoot
    _draw_mossy_boulder(c, 9, 8, 2, 1, moss_top=True)
    c.put(2, 8, "pine_base")
    c.put(1, 7, "sage_leaf")
    return c


# =============================================================================
# 12. REUSABLE MOSSY STONE TORO PAGODA LANTERN (16x22, 3 frames @ 3 FPS)
#     Frame 0 = Day paper screen | Frames 1-2 = Night warm flickering firebox
# =============================================================================

def make_prop_stone_toro() -> Canvas:
    """Reusable mossy stone Toro lantern (Day unlit + 2-frame Night warm flicker)."""
    frames: List[Canvas] = []
    for f in range(3):
        c = Canvas(16, 22)
        lx, top_y = 8, 2

        # Curved pagoda cap with lush moss accent
        cap = [
            (0, 0, 1, "sage_leaf"),
            (-2, 1, 3, "sage_leaf"),
            (-4, 2, 5, "muted_stone"),
            (-5, 3, 6, "deep_slate"),
        ]
        for x0, dy, x1, col in cap:
            y = top_y + dy
            c.put(lx + x0 - 1, y, "ink_plum")
            c.put(lx + x1, y, "ink_plum")
            for xx in range(lx + x0, lx + x1):
                c.put(xx, y, col if xx < lx + x1 - 1 else "deep_slate")
        c.put(lx, top_y - 1, "ink_plum")

        # Firebox chamber
        for dy in range(4, 10):
            y = top_y + dy
            c.put(lx - 4, y, "ink_plum")
            c.put(lx - 3, y, "muted_stone")
            c.put(lx + 2, y, "deep_slate")
            c.put(lx + 3, y, "ink_plum")
            for xx in range(lx - 2, lx + 2):
                if dy in (4, 9):
                    c.put(xx, y, "deep_slate")
                elif f == 0:
                    c.put(xx, y, "cream_paper" if xx < lx + 1 else "parchment_mid")
                elif f == 1:
                    c.put(xx, y, "honey_glow" if dy in (6, 7) and xx in (lx - 1, lx) else "amber_gold")
                else:
                    c.put(xx, y, "honey_glow" if dy in (5, 6, 7) and xx in (lx - 1, lx) else "amber_gold")

        # Pedestal collar, pillar & mossy base
        for dy, hw in [(10, 4), (11, 3), (12, 2), (13, 2), (14, 2), (15, 3), (16, 4), (17, 4)]:
            y = top_y + dy
            c.put(lx - hw - 1, y, "ink_plum")
            c.put(lx + hw, y, "ink_plum")
            for xx in range(lx - hw, lx + hw):
                if dy == 17:
                    col = "ink_plum"
                elif dy == 15 and xx < lx:
                    col = "sage_leaf"
                elif dy == 16 and xx < lx - 1:
                    col = "pine_base"
                elif xx < lx:
                    col = "muted_stone"
                else:
                    col = "deep_slate"
                c.put(xx, y, col)
        frames.append(c)
    return assemble_strip(frames)


# =============================================================================
# 13. REUSABLE LEANING YOUNG BAMBOO (16x40, 2 frames @ 2 FPS, flippable!)
# =============================================================================

def make_scenery_bamboo_leaning() -> Canvas:
    """Reusable curved young bamboo stalk with delicate arching leaf fronds.
    Breaks straight vertical edges organically on both left and right (flipped) diorama borders!"""
    frames: List[Canvas] = []
    for f in range(2):
        c = Canvas(16, 40)
        sw = 0.0 if f == 0 else -0.8
        for i in range(34):
            sy = 38 - i
            t = i / 33.0
            sx = int(round(11.0 - 3.6 * math.sin(t * math.pi * 0.78) + sw * t))
            is_node = (i % 8 == 3)
            c.put(sx - 1, sy, "ink_plum")
            c.put(sx + 2, sy, "ink_plum")
            if is_node:
                c.put(sx, sy, "moss_shadow")
                c.put(sx + 1, sy, "sprout_tip")
            else:
                c.put(sx, sy, "pine_base")
                c.put(sx + 1, sy, "sage_leaf")

        # Delicate arching bamboo leaf fronds poking naturally into open transparent space
        fronds = [
            (7, 7, -1),
            (10, 11, 1),
            (6, 15, -1),
            (8, 22, -1),
            (8, 4, -1),
        ]
        dx_sw = -1 if f == 1 else 0
        for fx, fy, d in fronds:
            for step in range(5):
                lx = fx + dx_sw + d * step
                ly = fy + (step // 2)
                col = "sprout_tip" if step < 2 else "sage_leaf"
                c.put(lx, ly, col)
                if step in (1, 2):
                    c.put(lx, ly + 1, "moss_shadow")
                if step == 4:
                    c.put(lx + d, ly + 1, "ink_plum")

        frames.append(c)
    return assemble_strip(frames)
