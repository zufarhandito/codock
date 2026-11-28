"""Hand-crafted modular pixel art for Biome 4: Maple Vale (Lembah Maple).

Includes:
- 8 native Maple Vale autumn lake species (16x16, 1 frame each, facing LEFT)
- 3 animated roaming autumn wildlife sprites:
  * wildlife_autumn_deer (20x20, 4f) — Strolling & drinking lakeside autumn stag
  * wildlife_autumn_fox  (16x12, 4f) — Trotting & sniffing cozy red fox
  * wildlife_autumn_duck (12x10, 4f) — Gliding autumn mallard duck on mirror lake
- 6 Maple Vale tall diorama & Smart Notch scenery/prop assets:
  * scenery_maple_vale_bg  (180x135, 1f) — V4 asymmetrical open-left -> soaring autumn hillside village
  * scenery_maple_vale_fg  (180x135, 1f) — V4 organic non-boxy foreground maple arch, pines, boulders & reeds
  * prop_campfire          (16x16, 4f)   — Crackling stone-ringed lakeside campfire
  * scenery_mini_maple     (16x22, 2f)   — Swaying crimson-gold mini maple (WORLD & Smart Notch)
  * scenery_autumn_bush    (24x16, 2f)   — Swaying crimson-amber autumn shrub (Smart Notch)
  * prop_autumn_mini_dock  (54x16, 1f)   — Weathered granite & timber autumn promenade dock

Strict Cozy Riverbank 24 palette & hard binary alpha (0 or 255).
"""

from __future__ import annotations
import math
import random
from typing import List, Tuple
from palette import Canvas, assemble_strip


# =============================================================================
# A. 8 NATIVE MAPLE VALE AUTUMN SPECIES (16x16 px, 1 frame each, facing LEFT)
# =============================================================================

def make_fish_maple_minnow() -> Canvas:
    """Common: Slender copper-amber stream minnow with crimson dorsal fin."""
    grid = [
        "................",
        "................",
        "................",
        "......KKK.......",
        ".....KTTTK......",
        "...KKOOOOOK..KK.",
        "..KOONNNOOOKKfK.",
        ".KOKONNPPNNKKTK.",
        ".KOONNPPPPNNKTK.",
        "..KKPPPPPPKKKfK.",
        "....KKKKKK...KK.",
        "......KCK.......",
        ".......K........",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(3, 7, "ink_plum")
    c.put(4, 6, "honey_glow")
    return c


def make_fish_copper_loach() -> Canvas:
    """Common: Warm burnt-sienna bottom-dwelling river loach with barbels."""
    grid = [
        "................",
        "................",
        "................",
        "................",
        ".....KKKKKK.....",
        "...KKCCOOCCKK.KK",
        "..KCOOCBCOOCCKCK",
        ".KCKCOOBCCOOCKOK",
        "K.KCOOOOOOOOCKCK",
        ".K.KKNNNNNNKK.KK",
        ".....KKKKKK.....",
        "................",
        "................",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(3, 7, "ink_plum")
    c.put(1, 8, "oak_warm")
    c.put(2, 9, "cedar_base")
    return c


def make_fish_amber_bitterling() -> Canvas:
    """Common: Plump iridescent amber-berry autumn bitterling."""
    grid = [
        "................",
        "................",
        ".....KKKKK......",
        "....KAAAAAK.....",
        "...KAAHHHAAK.KK.",
        "..KAAfEEEAAKKfK.",
        ".KAKfEEEEEAAKfK.",
        ".KAAfEEffAAAKTK.",
        ".KAAANNNNNAAKfK.",
        "..KKNNNNNNKK.KK.",
        "....KKKKKK......",
        ".....KTTK.......",
        "......KK........",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(3, 6, "ink_plum")
    c.put(4, 5, "cream_paper")
    return c


def make_fish_autumn_crayfish() -> Canvas:
    """Uncommon: Bright terracotta-crimson lakeside autumn crayfish."""
    grid = [
        "................",
        "..KK........KK..",
        ".KffK......KffK.",
        ".KfTK..KK..KTfK.",
        "..KTTKKffKKTTK..",
        "...KKfTTTTfKK...",
        "....KfKTTKfK....",
        "...KKfTTTTfKK...",
        "..KTTKTTTTKTTK..",
        "..K.KCTTTTKC.K..",
        "....KCTTTTKC....",
        "....KKTTTTKK....",
        "....KffTTffK....",
        ".....KKKKKK.....",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(6, 6, "ink_plum")
    c.put(9, 6, "ink_plum")
    c.put(7, 5, "amber_gold")
    c.put(8, 5, "amber_gold")
    return c


def make_fish_crimson_perch() -> Canvas:
    """Uncommon: Striped maple-crimson & golden autumn perch."""
    grid = [
        "................",
        "................",
        "....KKKKKKK.....",
        "...KffTTffTK....",
        "..KffKAAKTTfK.KK",
        ".KffKAAKAAKffKAK",
        ".KfKAAKAAKAAfKHK",
        ".KffAAKAAKAATKTK",
        ".KTTffAAAAffTKTK",
        "..KKTTPPPPTTK.KK",
        "....KKKKKKKK....",
        ".....KffK.......",
        "......KK........",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(3, 6, "ink_plum")
    c.put(4, 5, "honey_glow")
    return c


def make_fish_golden_medaka() -> Canvas:
    """Uncommon: Luminous golden-honey autumn ricefish with long fins."""
    grid = [
        "................",
        "................",
        "......KKKK......",
        ".....KHHHHK.....",
        "...KKHAAAAHKK.KK",
        "..KAAHHHHHHAAKHK",
        ".KAKAHHPPPAAAKAK",
        ".KAAAHHPPPAAAKHK",
        "..KKHAAAAAAHKKAK",
        "....KKKAAKKK..KK",
        ".....KHHHHK.....",
        "......KKKK......",
        "................",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(3, 6, "ink_plum")
    c.put(4, 5, "cream_paper")
    return c


def make_fish_harvest_salmon() -> Canvas:
    """Rare: Noble crimson-bodied, pine-green-headed autumn Harvest Salmon."""
    grid = [
        "................",
        "................",
        "......KKKKK.....",
        ".....KTTTTTK....",
        "..KKKGGffTTfKK.K",
        ".KGGGKffTTffTKfK",
        "KGGKGGfTTTTffKTK",
        "KGGGffTTTTTTfKTK",
        ".KKGffTTffTTfKTK",
        "...KKPPPPPPKKKfK",
        ".....KKKKKK...KK",
        "......KTTK......",
        ".......KK.......",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(3, 6, "ink_plum")
    c.put(4, 5, "sprout_tip")
    c.put(8, 6, "coral_fish")
    c.put(10, 7, "amber_gold")
    return c


def make_fish_ember_koi() -> Canvas:
    """Mythic: Flowing ember-gold, crimson & cream Autumn Lantern Koi."""
    grid = [
        "................",
        ".....KKKKK......",
        "....KHHHHHK.....",
        "...KHHAAAfHK.KK.",
        "..KHHPPffAAKKHHK",
        ".KAKPPffTTAAKAAK",
        ".KHHPPffTTAAKHHK",
        ".KAAffTTPPAAKffK",
        "..KKAAffPPAAKHHK",
        "...KKAAAAAKK.KK.",
        "....KHHHHHK.....",
        ".....KKKKK......",
        "................",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(3, 5, "ink_plum")
    c.put(2, 6, "amber_gold")
    c.put(6, 5, "coral_fish")
    c.put(8, 6, "soft_berry")
    c.put(14, 5, "cream_paper")
    return c


# =============================================================================
# B. 3 ANIMATED ROAMING AUTUMN WILDLIFE SPRITES
# =============================================================================

def make_wildlife_autumn_deer() -> Canvas:
    """20x20, 4 frames (facing LEFT): Graceful spotted autumn stag strolling & drinking."""
    frames: List[Canvas] = []
    # Frame 0: Walk stride A, Frame 1: Walk neutral, Frame 2: Walk stride B, Frame 3: Head lowered drinking
    for f in range(4):
        c = Canvas(20, 20)
        # Body (warm oak/sand coat with cream dappled spots)
        by = 10 if f != 1 else 9
        c.rect(7, by, 8, 4, "oak_warm")
        c.hline(8, by, 6, "sand_highlight")
        c.hline(8, by + 3, 6, "cedar_base")
        # Cute cream fallow-deer spots on back
        c.put(9, by + 1, "cream_paper")
        c.put(11, by + 1, "cream_paper")
        c.put(13, by + 1, "parchment_mid")
        # Fluffy short cream tail
        c.put(15, by, "cream_paper")
        c.put(16, by + 1, "parchment_mid")

        # Legs (4 frames of gentle walking / calm stance)
        if f == 0:
            legs = [(8, by + 4, 18), (10, by + 4, 17), (13, by + 4, 18), (15, by + 4, 17)]
        elif f == 1:
            legs = [(8, by + 4, 18), (9, by + 4, 18), (13, by + 4, 18), (14, by + 4, 18)]
        elif f == 2:
            legs = [(7, by + 4, 17), (9, by + 4, 18), (12, by + 4, 17), (14, by + 4, 18)]
        else:
            legs = [(8, by + 4, 18), (10, by + 4, 18), (13, by + 4, 18), (14, by + 4, 18)]
        for lx, y0, y1 in legs:
            for yy in range(y0, y1):
                c.put(lx, yy, "cedar_base" if yy < y1 - 1 else "bark_dark")

        # Neck, head & branching antlers
        if f < 3:
            hy = 6 if f != 1 else 5
            # Slender neck
            c.vline(7, hy + 2, by - hy, "oak_warm")
            c.vline(8, hy + 2, by - hy, "sand_highlight")
            # Head facing left
            c.rect(4, hy, 4, 3, "oak_warm")
            c.hline(4, hy, 3, "sand_highlight")
            c.put(3, hy + 1, "cedar_base")  # snout
            c.put(3, hy + 2, "ink_plum")    # nose
            c.put(5, hy + 1, "ink_plum")    # eye
            # Ear
            c.put(8, hy - 1, "oak_warm")
            # Branching autumn antlers
            c.put(6, hy - 1, "bark_dark")
            c.put(6, hy - 2, "bark_dark")
            c.put(5, hy - 3, "cedar_base")
            c.put(7, hy - 3, "bark_dark")
            c.put(7, hy - 4, "cedar_base")
            c.put(8, hy - 2, "bark_dark")
        else:
            # Frame 3: Head lowered peacefully to graze / sip lake water!
            c.line(7, by + 1, 4, by + 4, "oak_warm")
            c.line(7, by, 4, by + 3, "sand_highlight")
            c.rect(2, by + 4, 4, 3, "oak_warm")
            c.put(1, by + 6, "ink_plum")
            c.put(3, by + 5, "ink_plum")
            # Lowered antlers
            c.put(4, by + 3, "bark_dark")
            c.put(3, by + 2, "bark_dark")
            c.put(2, by + 1, "cedar_base")
            c.put(5, by + 2, "bark_dark")

        c.outline("ink_plum")
        frames.append(c)
    return assemble_strip(frames)


def make_wildlife_autumn_fox() -> Canvas:
    """16x12, 4 frames (facing LEFT): Cozy red fox trotting along the autumn lakeside."""
    frames: List[Canvas] = []
    for f in range(4):
        c = Canvas(16, 12)
        by = 5 if f in (0, 2) else 4
        # Body
        c.rect(5, by, 6, 3, "coral_fish")
        c.hline(6, by, 4, "amber_gold")
        c.hline(6, by + 2, 4, "terracotta")
        # Fluffy bushy tail with iconic cream tip!
        ty = by + (0 if f % 2 == 0 else -1)
        c.rect(11, ty, 3, 2, "coral_fish")
        c.put(11, ty + 1, "terracotta")
        c.put(13, ty, "cream_paper")
        c.put(14, ty, "cream_paper")
        c.put(14, ty + 1, "parchment_mid")
        # Head + pointed fox ears + cream cheek
        hy = by - 2 if f != 3 else by - 1
        c.rect(2, hy, 4, 3, "coral_fish")
        c.put(1, hy + 2, "ink_plum")  # nose
        c.put(2, hy + 2, "cream_paper")
        c.put(4, hy + 2, "cream_paper")
        c.put(3, hy + 1, "ink_plum")  # eye
        # Pointed ears
        c.put(3, hy - 1, "bark_dark")
        c.put(5, hy - 1, "bark_dark")
        # Dainty dark paws
        if f == 0:
            paws = [(5, by + 3, 11), (7, by + 3, 10), (9, by + 3, 11), (10, by + 3, 10)]
        elif f == 1:
            paws = [(6, by + 3, 11), (7, by + 3, 11), (9, by + 3, 11), (10, by + 3, 11)]
        elif f == 2:
            paws = [(4, by + 3, 10), (6, by + 3, 11), (8, by + 3, 10), (10, by + 3, 11)]
        else:
            paws = [(5, by + 3, 11), (6, by + 3, 11), (9, by + 3, 11), (10, by + 3, 11)]
        for px, y0, y1 in paws:
            for yy in range(y0, y1):
                c.put(px, yy, "bark_dark")
        c.outline("ink_plum")
        frames.append(c)
    return assemble_strip(frames)


def make_wildlife_autumn_duck() -> Canvas:
    """12x10, 4 frames (facing LEFT): Gliding autumn mallard duck on mirror lake."""
    frames: List[Canvas] = []
    for f in range(4):
        c = Canvas(12, 10)
        bob = 1 if f in (1, 3) else 0
        # Floating body
        c.rect(4, 4 + bob, 6, 3, "oak_warm")
        c.hline(5, 4 + bob, 4, "parchment_mid")
        c.hline(4, 5 + bob, 2, "cedar_base")  # warm chestnut breast
        c.put(10, 4 + bob, "bark_dark")       # curled tail feather
        c.put(9, 4 + bob, "cream_paper")
        # Emerald mallard head + cream neck ring + golden bill
        hy = (2 if f != 3 else 3) + bob
        c.rect(3, hy, 3, 2, "pine_base")
        c.put(3, hy, "sage_leaf")
        c.put(3, hy + 1, "ink_plum")          # eye
        c.hline(3, hy + 2, 2, "cream_paper")  # neck ring
        c.put(1, hy + 1, "amber_gold")        # bill
        c.put(2, hy + 1, "amber_gold")
        c.outline("ink_plum")
        # Subtle water ripple line beneath duck
        c.put(3, 8, "water_foam")
        c.put(8 + (f % 2), 8, "water_foam")
        frames.append(c)
    return assemble_strip(frames)


# =============================================================================
# C. V4 ASYMMETRICAL TALL MAPLE VALE SCENERY (180x135) & SMART NOTCH PROPS
# =============================================================================

MV_W, MV_H = 180, 135
MV_WATER_Y = 93


def _organic_side_bounds(y: int) -> Tuple[int, int]:
    """Asymmetrical non-boxy floating cove envelope (open left -> soaring autumn village right)."""
    wob = 1.8 * math.sin(y * 0.23) + 1.0 * math.cos(y * 0.51)
    if y < 60:
        left = 34.0 + (60 - y) * 0.85
        right = MV_W - 1 - (22.0 + max(0, 26 - y) * 0.6)
    elif y < MV_WATER_Y:
        t = (y - 60) / max(1.0, float(MV_WATER_Y - 60))
        left = 34.0 - 16.0 * (t ** 0.8)
        right = MV_W - 1 - (22.0 - 8.0 * math.sin(t * math.pi * 0.65))
    else:
        t = (y - MV_WATER_Y) / max(1.0, float(MV_H - 2 - MV_WATER_Y))
        left = 18.0 + 14.0 * (t ** 1.65)
        right = MV_W - 1 - (15.0 + 11.0 * (t ** 1.75))
    return int(round(left + wob)), int(round(right + wob * 0.7))


def _draw_feathery_crown(
    cv: Canvas,
    cx: int,
    cy: int,
    rx: int,
    ry: int,
    pal5: Tuple[str, str, str, str, str],
    rng: random.Random,
    light_dir: Tuple[float, float] = (-0.45, -0.88),
    spark_tips: bool = True,
) -> None:
    c_deep, c_sh, c_mid, c_lit, c_rim = pal5
    for dy in range(-ry - 2, ry + 3):
        for dx in range(-rx - 2, rx + 3):
            nx = dx / max(1.0, float(rx))
            ny = dy / max(1.0, float(ry))
            dist = math.sqrt(nx * nx + ny * ny)
            ang = math.atan2(ny, nx)
            serr = (
                0.15 * math.sin(ang * 4.0 + cx * 0.37)
                + 0.11 * math.cos(ang * 7.0 - cy * 0.41)
                + 0.07 * math.sin(ang * 11.0 + (cx + cy) * 0.2)
            )
            d = dist + serr
            if d > 1.06:
                continue
            if d > 0.84 and rng.random() < 0.42:
                continue
            sun = (nx * light_dir[0] + ny * light_dir[1]) * 0.65
            rim_boost = 0.38 if (ny < 0.08 and 0.60 < d < 1.02) else 0.0
            stip = (rng.random() - 0.5) * 0.34
            val = sun + rim_boost + (0.20 * (1.0 - d)) + stip
            if val > 0.68 and spark_tips:
                col = c_rim
            elif val > 0.34:
                col = c_lit
            elif val > -0.02:
                col = c_mid
            elif val > -0.38:
                col = c_sh
            else:
                col = c_deep
            cv.put(cx + dx, cy + dy, col)
    if spark_tips:
        for _ in range(max(3, rx // 2)):
            ang = rng.uniform(-math.pi * 0.94, -math.pi * 0.06)
            sx = cx + int(round(math.cos(ang) * (rx + rng.uniform(0.2, 1.4))))
            sy = cy + int(round(math.sin(ang) * (ry + rng.uniform(0.2, 1.3))))
            cv.put(sx, sy, c_rim if rng.random() < 0.55 else c_lit)


def _draw_pine(
    cv: Canvas,
    bx: int,
    by: int,
    height: int,
    half_w: int,
    rng: random.Random,
    pal3: Tuple[str, str, str] = ("ink_plum", "moss_shadow", "pine_base"),
    backlit_rim: str | None = None,
) -> None:
    c_dark, c_mid, c_hi = pal3
    for i in range(height):
        y = by - height + i
        prog = i / max(1, height - 1)
        tier = (i % 4) / 3.0
        w = int(round(half_w * (0.12 + 0.88 * (prog ** 0.88)) * (0.62 + 0.48 * tier)))
        if i < 2:
            w = 0
        for dx in range(-w, w + 1):
            if abs(dx) == w and i > 3 and rng.random() < 0.38:
                continue
            if abs(dx) == w - 1 and (i % 4 == 0) and i > 5 and rng.random() < 0.35:
                continue
            if backlit_rim and abs(dx) >= w - 1 and prog < 0.78 and rng.random() < 0.32:
                col = backlit_rim
            elif dx < -w * 0.1 and tier > 0.3 and rng.random() < 0.65:
                col = c_hi
            elif dx <= w * 0.3 and rng.random() < 0.62:
                col = c_mid
            else:
                col = c_dark
            cv.put(bx + dx, y, col)


def _draw_bezier_branch(
    cv: Canvas,
    p0: Tuple[float, float],
    p1: Tuple[float, float],
    p2: Tuple[float, float],
    w0: float,
    w2: float,
    c_dark: str,
    c_mid: str,
    c_lit: str,
    steps: int = 30,
) -> None:
    for i in range(steps + 1):
        t = i / steps
        mt = 1.0 - t
        x = mt * mt * p0[0] + 2 * mt * t * p1[0] + t * t * p2[0]
        y = mt * mt * p0[1] + 2 * mt * t * p1[1] + t * t * p2[1]
        tx = 2 * mt * (p1[0] - p0[0]) + 2 * t * (p2[0] - p1[0])
        ty = 2 * mt * (p1[1] - p0[1]) + 2 * t * (p2[1] - p1[1])
        tlen = max(0.001, math.hypot(tx, ty))
        nx, ny = -ty / tlen, tx / tlen
        r = (w0 * (1.0 - t) + w2 * t) * 0.5
        ir = int(math.ceil(r))
        for k in range(-ir, ir + 1):
            px = int(round(x + nx * k))
            py = int(round(y + ny * k))
            if abs(k) <= r + 0.15:
                facing_sun = px < x
                if facing_sun and abs(k) >= max(0.0, r - 0.85):
                    col = c_lit
                elif k == 0 or abs(k) < r * 0.55:
                    col = c_mid
                else:
                    col = c_dark
                cv.put(px, py, col)


def _draw_boulder(
    cv: Canvas,
    cx: int,
    cy: int,
    rx: int,
    ry: int,
    rng: random.Random,
    moss_top: bool = True,
    leaves_top: bool = True,
) -> None:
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
            if x < 2 or x > MV_W - 3 or y > MV_H - 2:
                continue
            if d > 0.87 and (dy > 0 or dx > rx * 0.4):
                col = "ink_plum"
            else:
                lit = -nx * 0.55 - ny * 0.70 + (0.14 * math.sin((x - y) * 0.45))
                if moss_top and ny < -0.45 and d < 0.90 and rng.random() < 0.72:
                    col = "pine_base" if lit > 0.25 else "moss_shadow"
                elif lit > 0.42:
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
            if cv.get(lx, ly)[3] == 255:
                cv.put(lx, ly, rng.choice(["coral_fish", "amber_gold", "terracotta", "honey_glow"]))


def _draw_chalet(cv: Canvas, x: int, y: int, w: int, h: int, roof_h: int, style: str) -> None:
    if style == "timber":
        wall_lit, wall_mid, wall_sh = "oak_warm", "cedar_base", "bark_dark"
        roof_lit, roof_mid, roof_sh = "muted_stone", "deep_slate", "ink_plum"
    elif style == "plaster":
        wall_lit, wall_mid, wall_sh = "cream_paper", "parchment_mid", "sand_highlight"
        roof_lit, roof_mid, roof_sh = "terracotta", "soft_berry", "bark_dark"
    else:
        wall_lit, wall_mid, wall_sh = "cream_paper", "parchment_mid", "muted_stone"
        roof_lit, roof_mid, roof_sh = "denim_cozy", "deep_slate", "ink_plum"

    for fx in range(x - 1, x + w + 1):
        cv.put(fx, y + h, "deep_slate" if fx % 2 == 0 else "muted_stone")
        cv.put(fx, y + h + 1, "ink_plum")

    for wy in range(y, y + h):
        for wx in range(x, x + w):
            if wx == x or wx == x + w - 1:
                col = "ink_plum" if style == "timber" else "deep_slate"
            elif style == "timber":
                col = wall_mid if wy % 2 == 0 else (wall_lit if wx < x + int(w * 0.65) else wall_sh)
            else:
                is_beam = (wy == y + h // 2) or (wx == x + w // 2) or (wy == y)
                if is_beam:
                    col = "bark_dark" if style == "plaster" else "deep_slate"
                elif wx > x + int(w * 0.68):
                    col = wall_sh
                elif wx < x + int(w * 0.35):
                    col = wall_lit
                else:
                    col = wall_mid
            cv.put(wx, wy, col)

    if style != "tower":
        chx = x + w - 5
        for cy in range(y - roof_h - 1, y - 1):
            cv.put(chx, cy, "muted_stone")
            cv.put(chx + 1, cy, "deep_slate")
            cv.put(chx + 2, cy, "ink_plum")

    for r in range(roof_h):
        ry = y - roof_h + r
        factor = 0.45 if style == "tower" else 0.34
        inset = int(round((roof_h - 1 - r) * (w * factor) / max(1, roof_h - 1)))
        rx0 = x - 2 + inset
        rx1 = x + w + 1 - inset
        for rx in range(rx0, rx1 + 1):
            if r == roof_h - 1:
                col = "ink_plum"
            elif r == 0:
                col = roof_lit
            else:
                shingle = (rx + r) % 3 == 0
                if rx < x + w // 2:
                    col = roof_mid if shingle else roof_lit
                else:
                    col = roof_sh if shingle else roof_mid
                if style == "timber" and ((rx == x + 5 and r == roof_h - 3) or (rx == x + w - 6 and r == roof_h - 2)):
                    col = "coral_fish"
                elif style == "timber" and rx == x + w // 2 and r == 2:
                    col = "amber_gold"
            cv.put(rx, ry, col)

    if style == "tower":
        cx = x + w // 2
        for ty in range(y - roof_h - 5, y - roof_h):
            cv.put(cx, ty, "ink_plum" if ty > y - roof_h - 3 else "deep_slate")
        cv.put(cx, y - roof_h - 3, "amber_gold")

    if w >= 26 and style != "tower":
        gx = x + 3
        gw = 11
        for gr in range(5):
            gy = y - 1 - gr
            for gdx in range(gr, gw - gr):
                cv.put(gx + gdx, gy, wall_mid if gdx > gr and gdx < gw - gr - 1 else "ink_plum")
        cv.rect(gx + 4, y - 3, 3, 2, "amber_gold")

    if style == "tower":
        cx = x + w // 2
        cv.rect(cx - 2, y + 3, 4, 4, "ink_plum")
        cv.rect(cx - 1, y + 4, 2, 2, "amber_gold")
        if h >= 14:
            cv.rect(cx - 2, y + 9, 4, 3, "ink_plum")
            cv.rect(cx - 1, y + 10, 2, 1, "oak_warm")
    else:
        rows = [y + 3, y + 9] if h >= 14 else [y + 3]
        cols = [x + 3, x + 10, x + w - 7] if w >= 24 else ([x + 3, x + w - 7] if w >= 16 else [x + w // 2 - 2])
        for ri, wy in enumerate(rows):
            for ci, wx in enumerate(cols):
                if ri == len(rows) - 1 and len(cols) == 3 and ci == 1:
                    cv.rect(wx, wy, 4, h - (wy - y), "bark_dark")
                    cv.rect(wx + 1, wy + 1, 2, h - (wy - y) - 1, "cedar_base")
                    continue
                cv.rect(wx - 1, wy - 1, 5, 5, "ink_plum")
                cv.rect(wx, wy, 3, 3, "oak_warm")
                cv.put(wx, wy, "amber_gold")
                cv.put(wx + 2, wy + 1, "amber_gold")
                cv.put(wx + 1, wy + 1, "bark_dark")


def make_scenery_maple_vale_bg() -> Canvas:
    """180x135, 1f: V4 Asymmetrical open-left -> soaring 6-building autumn hillside village."""
    rng = random.Random(20261130)
    cv = Canvas(MV_W, MV_H)

    PAL_CRIMSON = ("ink_plum", "bark_dark", "soft_berry", "terracotta", "coral_fish")
    PAL_BURNT = ("bark_dark", "cedar_base", "terracotta", "coral_fish", "amber_gold")
    PAL_GOLDEN = ("bark_dark", "cedar_base", "oak_warm", "amber_gold", "honey_glow")
    PAL_RUSSET = ("ink_plum", "bark_dark", "cedar_base", "oak_warm", "sand_highlight")
    pals = [PAL_BURNT, PAL_GOLDEN, PAL_CRIMSON, PAL_RUSSET]

    def ridge_far(x: int) -> int:
        low_left = 11.0 * math.exp(-((x - 34.0) / 30.0) ** 2)
        mid_swell = 22.0 * math.exp(-((x - 94.0) / 36.0) ** 2)
        tall_right = 54.0 * math.exp(-((x - 144.0) / 42.0) ** 2)
        return int(round(76.0 - max(low_left, mid_swell, tall_right)))

    for x in range(18, MV_W - 14):
        base_y = ridge_far(x)
        spire = 3.6 * max(0.0, math.sin(x * 0.52) * math.cos(x * 0.21))
        crown = 1.9 * abs(math.sin(x * 0.30 + 0.7)) + 1.1 * abs(math.cos(x * 0.69))
        y_top = max(14, int(round(base_y - spire - crown)))
        col_shade = math.sin(x * 0.45) + 0.5 * math.cos(x * 1.11)
        for y in range(y_top, MV_WATER_Y):
            lb, rb = _organic_side_bounds(y)
            if x < lb or x > rb:
                continue
            d = y - y_top
            if d <= 2 or (d <= 5 and col_shade > 0.52):
                col = "sand_highlight"
            elif d <= 13:
                col = "muted_stone" if col_shade > -0.35 else "denim_cozy"
            else:
                col = "denim_cozy" if col_shade < 0.45 else "muted_stone"
            cv.put(x, y, col)

    def ridge_mid(x: int) -> int:
        low_left = 7.0 * math.exp(-((x - 42.0) / 28.0) ** 2)
        mid_slope = 22.0 * math.exp(-((x - 102.0) / 38.0) ** 2)
        high_right = 40.0 * math.exp(-((x - 142.0) / 40.0) ** 2)
        return int(round(84.0 - max(low_left, mid_slope, high_right)))

    for x in range(18, MV_W - 14):
        y0 = ridge_mid(x)
        for y in range(y0, MV_WATER_Y):
            lb, rb = _organic_side_bounds(y)
            if lb <= x <= rb:
                cv.put(x, y, "bark_dark" if (x + y) % 2 == 0 else "cedar_base")

    for px in range(28, 160, 9):
        py = ridge_mid(px) + rng.randint(4, 10)
        ph = rng.randint(10, 14) if px < 72 else rng.randint(15, 23)
        _draw_pine(
            cv,
            px + rng.randint(-2, 2),
            min(MV_WATER_Y - 2, py + 7),
            ph,
            rng.randint(3, 5),
            rng,
            pal3=("deep_slate", "moss_shadow", "pine_base"),
        )

    for i, tx in enumerate(range(24, 162, 9)):
        ty = ridge_mid(tx) + rng.randint(-1, 3)
        rx = rng.randint(5, 7) if tx < 65 else rng.randint(7, 10)
        ry = rng.randint(4, 5) if tx < 65 else rng.randint(5, 7)
        _draw_feathery_crown(cv, tx + rng.randint(-2, 2), ty, rx, ry, pals[(i * 3 + 1) % 4], rng)

    # Tiered hillside village (6 buildings!)
    _draw_chalet(cv, 128, 37, 13, 19, 13, "tower")
    _draw_feathery_crown(cv, 122, 52, 9, 6, PAL_GOLDEN, rng)
    _draw_feathery_crown(cv, 145, 50, 10, 7, PAL_BURNT, rng)

    _draw_chalet(cv, 94, 50, 22, 13, 8, "plaster")
    _draw_feathery_crown(cv, 86, 61, 9, 6, PAL_CRIMSON, rng)
    _draw_feathery_crown(cv, 118, 60, 9, 6, PAL_GOLDEN, rng)

    _draw_chalet(cv, 124, 58, 20, 12, 7, "plaster")
    _draw_feathery_crown(cv, 149, 67, 10, 7, PAL_CRIMSON, rng)

    for i, tx in enumerate(range(26, 158, 10)):
        y_off = 82 if tx < 66 else 77
        _draw_feathery_crown(
            cv,
            tx,
            y_off + rng.randint(-2, 2),
            rng.randint(7, 9),
            rng.randint(5, 6),
            pals[(i * 5 + 2) % 4],
            rng,
        )
    for px in (62, 96, 146):
        _draw_pine(cv, px, MV_WATER_Y - 1, rng.randint(15, 22), 5, rng, backlit_rim="amber_gold")

    # Center-left modest waterfront lodge (keeps left sky wide open!)
    _draw_chalet(cv, 66, 75, 25, 16, 7, "timber")
    for vx in range(66, 91):
        cv.put(vx, 89, "oak_warm" if vx % 2 == 0 else "cedar_base")
        if vx % 4 == 0:
            cv.put(vx, 90, "bark_dark")

    # Hero right 2-story timber lodge + cream plaster wing
    _draw_chalet(cv, 140, 77, 15, 14, 6, "plaster")
    _draw_chalet(cv, 106, 71, 35, 20, 9, "timber")

    _draw_feathery_crown(cv, 34, 84, 9, 6, PAL_CRIMSON, rng)
    _draw_feathery_crown(cv, 48, 83, 10, 6, PAL_GOLDEN, rng)
    _draw_feathery_crown(cv, 59, 85, 8, 5, PAL_BURNT, rng)
    _draw_feathery_crown(cv, 97, 83, 9, 6, PAL_CRIMSON, rng)
    _draw_feathery_crown(cv, 154, 84, 8, 6, PAL_GOLDEN, rng)
    _draw_pine(cv, 26, MV_WATER_Y - 1, 18, 5, rng, backlit_rim="amber_gold")

    # Stone waterfront promenade (roaming deer & fox walk right along here!)
    lb, rb = _organic_side_bounds(MV_WATER_Y - 1)
    for x in range(lb, rb + 1):
        cv.put(x, MV_WATER_Y - 2, "cedar_base" if x % 3 == 0 else "muted_stone")
        cv.put(x, MV_WATER_Y - 1, "deep_slate" if x % 2 == 0 else "bark_dark")
        cv.put(x, MV_WATER_Y, "ink_plum")
    for x in range(112, 128):
        cv.put(x, MV_WATER_Y, "oak_warm" if x % 2 == 0 else "cedar_base")
        cv.put(x, MV_WATER_Y + 1, "bark_dark")
    cv.put(114, MV_WATER_Y + 2, "bark_dark")
    cv.put(125, MV_WATER_Y + 2, "bark_dark")

    return cv


def make_scenery_maple_vale_fg() -> Canvas:
    """180x135, 1f: V4 non-boxy foreground — open left reeds/boulders + right grand maple/pines/camp."""
    rng = random.Random(20261131)
    cv = Canvas(MV_W, MV_H)

    FG_CRIMSON = ("ink_plum", "bark_dark", "soft_berry", "terracotta", "coral_fish")
    FG_AMBER = ("bark_dark", "terracotta", "coral_fish", "amber_gold", "honey_glow")
    FG_GOLD = ("bark_dark", "cedar_base", "oak_warm", "amber_gold", "honey_glow")

    # LEFT: Low, airy open cove shoreline
    _draw_boulder(cv, 19, 118, 10, 6, rng, moss_top=True, leaves_top=True)
    _draw_boulder(cv, 28, 125, 11, 6, rng, moss_top=True, leaves_top=True)
    _draw_boulder(cv, 38, 129, 7, 4, rng, moss_top=True, leaves_top=True)
    _draw_feathery_crown(cv, 15, 110, 9, 6, FG_AMBER, rng, light_dir=(0.4, -0.85))
    _draw_feathery_crown(cv, 22, 113, 6, 4, FG_CRIMSON, rng, light_dir=(0.4, -0.85))
    for py in range(113, 124):
        cv.put(32, py, "oak_warm" if py < 116 else "cedar_base")
        cv.put(33, py, "bark_dark")
    cv.put(32, 112, "sand_highlight")
    for rx, rh in [(24, 14), (27, 17), (30, 12), (35, 13)]:
        by = 121 if rx < 30 else 126
        for i in range(rh):
            sway = int(round(math.sin(i * 0.25) * 1.2))
            col = "amber_gold" if i > rh - 4 else ("oak_warm" if i > rh // 2 else "cedar_base")
            cv.put(rx + sway, by - i, col)
        if rx in (27, 35):
            cv.rect(rx, by - rh + 2, 2, 4, "bark_dark")

    # RIGHT: Soaring sculptural pines + sweeping dark-bark golden maple arch + mossy headland
    _draw_pine(cv, 161, 110, 58, 12, rng, backlit_rim="amber_gold")
    _draw_pine(cv, 151, 108, 40, 9, rng, backlit_rim="oak_warm")
    _draw_feathery_crown(cv, 162, 34, 12, 9, FG_AMBER, rng, light_dir=(-0.6, -0.8))

    _draw_bezier_branch(cv, (161, 112), (156, 78), (159, 34), 5.4, 2.0, "ink_plum", "bark_dark", "oak_warm", 36)
    _draw_bezier_branch(cv, (159, 107), (154, 111), (148, 115), 2.6, 1.0, "ink_plum", "bark_dark", "cedar_base", 12)
    _draw_bezier_branch(cv, (159, 46), (145, 30), (120, 17), 2.8, 0.85, "ink_plum", "bark_dark", "amber_gold", 28)
    _draw_bezier_branch(cv, (151, 42), (141, 41), (132, 35), 1.6, 0.7, "ink_plum", "bark_dark", "oak_warm", 16)

    _draw_feathery_crown(cv, 156, 20, 12, 8, FG_GOLD, rng, light_dir=(-0.6, -0.85))
    _draw_feathery_crown(cv, 136, 16, 12, 7, FG_GOLD, rng, light_dir=(-0.65, -0.8))
    _draw_feathery_crown(cv, 119, 20, 10, 5, FG_AMBER, rng, light_dir=(-0.6, -0.8))
    _draw_feathery_crown(cv, 169, 32, 9, 8, FG_GOLD, rng, light_dir=(-0.55, -0.8))
    _draw_feathery_crown(cv, 167, 55, 8, 6, FG_CRIMSON, rng, light_dir=(-0.6, -0.8))
    _draw_feathery_crown(cv, 144, 33, 8, 5, FG_AMBER, rng, light_dir=(-0.6, -0.8))
    for hx, hy in [(112, 22), (117, 25), (126, 30), (134, 37), (173, 43)]:
        cv.put(hx, hy, "amber_gold")
        cv.put(hx - 1, hy + 1, "honey_glow")
        cv.put(hx, hy + 2, "coral_fish")

    _draw_boulder(cv, 147, 114, 16, 9, rng, moss_top=True, leaves_top=True)
    _draw_boulder(cv, 162, 117, 11, 8, rng, moss_top=True, leaves_top=True)
    _draw_boulder(cv, 136, 122, 14, 8, rng, moss_top=True, leaves_top=True)
    _draw_boulder(cv, 154, 125, 13, 7, rng, moss_top=False, leaves_top=False)
    _draw_boulder(cv, 126, 129, 9, 4, rng, moss_top=True, leaves_top=True)
    _draw_feathery_crown(cv, 167, 105, 8, 5, FG_AMBER, rng, light_dir=(-0.5, -0.8))

    # Stacked split firewood logs beside the campfire spot
    for lx, ly in [(156, 108), (159, 108), (157, 106)]:
        cv.rect(lx, ly, 3, 2, "cedar_base")
        cv.put(lx, ly, "sand_highlight")
        cv.put(lx + 2, ly + 1, "bark_dark")

    return cv


def make_prop_campfire() -> Canvas:
    """16x16, 4 frames: Crackling stone-ringed lakeside campfire with animated flames & embers."""
    frames: List[Canvas] = []
    for f in range(4):
        c = Canvas(16, 16)
        cx, cy = 8, 12
        # Ash bed & crossed logs
        c.rect(cx - 5, cy, 11, 3, "ink_plum")
        c.rect(cx - 4, cy, 9, 2, "bark_dark")
        c.put(cx - 2, cy, "terracotta")
        c.put(cx + 2, cy, "terracotta")
        # River stone ring
        for sx, sy in [(cx - 5, cy + 1), (cx - 3, cy + 2), (cx, cy + 2), (cx + 3, cy + 2), (cx + 5, cy + 1)]:
            c.rect(sx - 1, sy, 3, 2, "ink_plum")
            c.rect(sx - 1, sy, 2, 2, "deep_slate")
            c.put(sx - 1, sy, "muted_stone")
        # Flickering flame tongues
        lean = (-1, 0, 1, 0)[f]
        tall = (0, 1, 0, 1)[f]
        c.rect(cx - 2, cy - 2, 5, 3, "terracotta")
        c.rect(cx - 2 + (lean if lean < 0 else 0), cy - 3, 4, 3, "coral_fish")
        c.rect(cx - 1, cy - 4 - tall, 3, 3 + tall, "amber_gold")
        c.put(cx + lean, cy - 5 - tall, "amber_gold")
        c.put(cx, cy - 2, "honey_glow")
        c.put(cx - 1 + (f % 2), cy - 3, "honey_glow")
        # Rising ember sparks
        c.put(cx - 2 + f, cy - 7 - (f % 2), "amber_gold")
        c.put(cx + 2 - (f % 3), cy - 9 - ((f + 1) % 2), "honey_glow")
        frames.append(c)
    return assemble_strip(frames)


def make_scenery_mini_maple() -> Canvas:
    """16x22, 2 frames: Swaying crimson-amber mini maple tree for WORLD emblem & Smart Notch."""
    frames: List[Canvas] = []
    for f in range(2):
        c = Canvas(16, 22)
        sway = f
        # Trunk
        c.rect(7, 13, 2, 8, "bark_dark")
        c.vline(7, 14, 6, "cedar_base")
        c.put(6, 20, "bark_dark")
        c.put(9, 20, "bark_dark")
        # Layered crimson-amber-gold crown
        c.ellipse(7.5 + sway, 9.5, 5.5, 4.5, "soft_berry")
        c.ellipse(7.0 + sway, 8.5, 5.0, 3.8, "terracotta")
        c.ellipse(6.8 + sway, 7.2, 4.2, 3.0, "coral_fish")
        c.ellipse(6.5 + sway, 6.0, 3.2, 2.0, "amber_gold")
        c.put(5 + sway, 5, "honey_glow")
        c.put(7 + sway, 4, "honey_glow")
        c.put(10 + sway, 7, "amber_gold")
        c.outline("ink_plum")
        frames.append(c)
    return assemble_strip(frames)


def make_scenery_autumn_bush() -> Canvas:
    """24x16, 2 frames: Swaying crimson-amber autumn shrub for Smart Notch."""
    frames: List[Canvas] = []
    for f in range(2):
        c = Canvas(24, 16)
        sw = f
        c.ellipse(12, 11, 9.5, 4.2, "bark_dark")
        c.ellipse(8 + sw, 9.5, 5.5, 3.6, "terracotta")
        c.ellipse(15 + sw, 9.5, 5.5, 3.6, "soft_berry")
        c.ellipse(12 + sw, 8.2, 6.0, 3.4, "coral_fish")
        c.ellipse(11 + sw, 6.8, 4.2, 2.0, "amber_gold")
        c.put(9 + sw, 6, "honey_glow")
        c.put(13 + sw, 6, "honey_glow")
        c.put(16 + sw, 8, "amber_gold")
        c.outline("ink_plum")
        frames.append(c)
    return assemble_strip(frames)


def make_prop_autumn_mini_dock() -> Canvas:
    """54x16, 1f: Weathered timber & mossy granite autumn promenade dock with fallen leaves."""
    c = Canvas(54, 16)
    # Stone & cedar pier posts
    for px in (6, 18, 34, 46):
        c.rect(px, 6, 3, 9, "bark_dark")
        c.vline(px, 6, 9, "cedar_base")
    # Deck planks
    c.rect(2, 4, 50, 4, "cedar_base")
    c.hline(2, 4, 50, "oak_warm")
    c.hline(2, 7, 50, "bark_dark")
    for x in range(4, 50, 6):
        c.vline(x, 4, 4, "bark_dark")
    # Fallen maple & golden leaves scattered along deck planks
    for lx, col in [(7, "coral_fish"), (14, "amber_gold"), (23, "terracotta"), (36, "amber_gold"), (43, "coral_fish"), (48, "honey_glow")]:
        c.put(lx, 4, col)
        c.put(lx + 1, 5, "terracotta" if col != "amber_gold" else "amber_gold")
    c.outline("ink_plum")
    return c
