"""Hand-crafted pixel art for Biome 2: Bamboo Mist Gorge.

Includes:
- 8 native Bamboo Mist Gorge fish species (16x16, 1 frame each)
- 5 modular gorge scenery/notch assets (cliffs, banks, bamboo dock, mini bamboo, mini bamboo dock)
Strict Cozy Riverbank 24 palette & hard binary alpha (0 or 255).
"""

from __future__ import annotations
import math
from typing import List
from palette import Canvas, assemble_strip


# =============================================================================
# A. 8 NATIVE BAMBOO MIST GORGE FISH (16x16 px, 1 frame each, facing LEFT)
# =============================================================================

def make_fish_bamboo_minnow() -> Canvas:
    """Common: Sleek jade-backed Bamboo Minnow with bright sprout stripe & cream belly."""
    grid = [
        "................",
        "................",
        "................",
        "................",
        "......KKKKK.....",
        "....KKLLlLGKK..K",
        "..KKLllLLGGGGKKK",
        ".KLKPPPPPllGGGLK",
        ".KPPPPPPPPPPKLLK",
        "..KKWWPPPPPpKKGK",
        "....KKKKKKK....K",
        "................",
        "................",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(3, 7, "ink_plum")
    c.put(4, 6, "cream_paper")
    c.put(8, 6, "sprout_tip")
    c.put(10, 7, "sage_leaf")
    return c


def make_fish_jade_goby() -> Canvas:
    """Common: Plump stone-hugging Jade Goby with speckled pine fins & warm belly."""
    grid = [
        "................",
        "................",
        "................",
        ".....KKKKKK.....",
        "....KGgLLgGK....",
        "..KKGGLLLLGGK.KK",
        ".KGLKLLgLLGGKKGK",
        "KGGLLLLggLLGGGLK",
        ".KGppNNNNppGKLGK",
        "..KKpNNNNppKK.KK",
        "....KKggKK......",
        "......KK........",
        "................",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(4, 6, "ink_plum")
    c.put(5, 5, "amber_gold")
    c.put(7, 6, "sprout_tip")
    c.put(10, 6, "moss_shadow")
    c.put(13, 7, "sage_leaf")
    return c


def make_fish_mist_loach() -> Canvas:
    """Common: Silky blue-mist banded loach with delicate pale whiskers."""
    grid = [
        "................",
        "................",
        "................",
        "................",
        ".....KKKKKKK....",
        "...KKwWwwrwwKK.K",
        "..KwKWWwrrwwrKKw",
        ".KwwWWrrwwrrwwWK",
        "..KWWPPPPPPwwK.K",
        "...KKPPPPPPKK...",
        ".....KKKKKK.....",
        "................",
        "................",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    # Delicate mist whiskers
    c.put(0, 7, "ink_plum")
    c.put(0, 8, "water_foam")
    c.put(4, 6, "ink_plum")
    c.put(6, 5, "cream_paper")
    c.put(14, 7, "water_foam")
    c.put(15, 7, "ink_plum")
    return c


def make_fish_emerald_perch() -> Canvas:
    """Uncommon: Deep-bodied Emerald Perch with vertical moss stripes & amber eye."""
    grid = [
        "................",
        "................",
        ".....KKKKKK.....",
        "....KGLlGGLK....",
        "...KGGLLGGLGK.KK",
        "..KGLgLLgLLGKKGK",
        ".KGAKLLgLLgGKLLK",
        ".KGgLLgLLgLLKGLK",
        ".KGWppLLgppGKGGK",
        "..KKWWppppWKK.KK",
        "....KKGGKK......",
        "......KK........",
        "................",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(3, 6, "amber_gold")
    c.put(4, 6, "ink_plum")
    c.put(6, 4, "sprout_tip")
    c.put(9, 5, "moss_shadow")
    c.put(13, 6, "sprout_tip")
    return c


def make_fish_gorge_crab() -> Canvas:
    """Uncommon: Cozy Gorge River Crab with terracotta shell, mossy back & raised pincers."""
    grid = [
        "................",
        "................",
        "..KK........KK..",
        ".KffK......KffK.",
        ".KfTK.KKKK.KTfK.",
        "..KTTKTTTTKTTK..",
        "...KKfTTTTfKK...",
        "..KTTfGGGGfTTK..",
        ".KTTffTTTTffTTK.",
        "..K.KTTTTTTK.K..",
        ".K..KNNNNNNK..K.",
        "K..K.KKKKKK.K..K",
        "...K........K...",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    # Cute bright stalk eyes + shell gleam
    c.put(6, 5, "ink_plum")
    c.put(9, 5, "ink_plum")
    c.put(7, 6, "honey_glow")
    c.put(8, 7, "sage_leaf")
    return c


def make_fish_bamboo_eel() -> Canvas:
    """Rare: Sinuous segmented Banded Bamboo Eel with golden crest & jade nodes."""
    grid = [
        "................",
        "................",
        "....KKKK........",
        "...KAHHAK.......",
        "..KGGLLGGK......",
        ".KGKLLlGGGK..KK.",
        ".KGGLLgLLGGKKlGK",
        "..KKlGGgLLGGGLGK",
        "....KGGgLLgLLGK.",
        "....KllGGgLLKK..",
        ".....KKGGGGK....",
        ".......KKKK.....",
        "................",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(3, 5, "ink_plum")
    c.put(4, 4, "honey_glow")
    c.put(6, 5, "sprout_tip")
    c.put(9, 7, "amber_gold")
    c.put(13, 6, "sprout_tip")
    return c


def make_fish_cloud_koi() -> Canvas:
    """Rare: Ethereal Cloud Fin Koi with cream-foam veil fins & soft-berry crown spot."""
    grid = [
        "................",
        "......KKKK......",
        ".....KWWWWK..KK.",
        "...KKWPPPPWKKWWK",
        "..KWWPEEPPPWWPWK",
        ".KWKPPPPwPPPPWWK",
        ".KPPKPPwwWPPKWWK",
        ".KPPWPPwWPPWKWWK",
        "..KWWPPPPWWKKPWK",
        "...KKWWWWKK..KK.",
        ".....KWWK.......",
        "......KK........",
        "................",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(3, 5, "ink_plum")
    c.put(5, 4, "soft_berry")
    c.put(6, 4, "coral_fish")
    c.put(8, 5, "river_shallow")
    c.put(13, 5, "cream_paper")
    c.put(14, 6, "water_foam")
    return c


def make_fish_mist_dragon() -> Canvas:
    """Mythic: Legendary Mist Dragon Fish — emerald & gold whiskered river dragon with mist aura."""
    grid = [
        "................",
        "....KKK..KKK....",
        "...KHHAKKAAHK...",
        "..KHAALLLGGAHK..",
        ".KAKLLlGGLLGGKK.",
        "KHHKLlGGgLLGGWPK",
        ".KGGLLGGAAgLLWWK",
        "..KWWLLGGAALLWPK",
        "..K.KWWLLLLWWKK.",
        ".K...KKWWWWKK...",
        ".......KKKK.....",
        "................",
        "................",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    # Glowing dragon whiskers & spirit sparkles
    c.put(0, 6, "honey_glow")
    c.put(1, 7, "amber_gold")
    c.put(0, 8, "water_foam")
    c.put(3, 5, "ink_plum")
    c.put(4, 5, "honey_glow")
    c.put(14, 4, "honey_glow")
    c.put(12, 10, "water_foam")
    return c


# =============================================================================
# B. BAMBOO MIST GORGE MODULAR SCENERY (180x44, 180x90, 64x48, 54x16, 32x22)
# =============================================================================

def make_scenery_bamboo_cliffs() -> Canvas:
    """180x44 px (1 frame, drawn at oy+14 -> world y=14..57):
    Open-sky asymmetric Guilin karst peaks + distant misty foothills for Layer 1 depth.
    Leaves generous open sky above x=44..148 so clouds/moon/Peek toolbar breathe naturally!
    """
    art = Canvas(180, 44)

    def karst_peak_y(x: int) -> int | None:
        if x < 42 or x > 152:
            return None
        # World y minus 14 -> local y in 0..43
        r1 = 10 + int(abs(x - 61) * 0.72) + int(math.sin(x * 0.35) * 1.4)
        dx2 = x - 96
        r2 = 6 + int((abs(dx2) ** 1.35) * (0.48 if dx2 < 0 else 0.32)) + int(math.cos(x * 0.42) * 1.3)
        dx3 = x - 127
        r3 = 13 + int((abs(dx3) ** 1.28) * (0.42 if dx3 < 0 else 0.55)) + int(math.sin(x * 0.38) * 1.2)
        return min(r1, r2, r3, 31)

    # 1. Far misty limestone karst ridges (center-right scenic valley vista!)
    for x in range(44, 152):
        py = karst_peak_y(x)
        if py is None:
            continue
        for y in range(py, 40):
            is_left_slope = (83 <= x <= 96) or (114 <= x <= 127)
            if y == py:
                col = "river_shallow" if x > 80 else "muted_stone"
            elif y < py + 3 and is_left_slope:
                col = "river_shallow" if x > 112 else "river_mid"
            elif y < 24:
                col = "river_mid" if x > 112 else "river_deep"
            elif y < 30:
                col = "river_deep" if x < 110 else "river_mid"
            else:
                # Cool valley mist pooling at the foot of the distant karst peaks
                col = "river_shallow" if (y >= 32 and x > 82) else "river_mid"
            art.put(x, y, col)

    # 2. Gentle rolling distant mossy foothills in the open valley (local y=29..41 -> world y=43..55)
    for x in range(78, 158):
        hill_y = 29 + int(math.sin((x - 80) * 0.085) * 2.8) + int(math.cos(x * 0.22) * 0.8)
        for y in range(hill_y, 41):
            if y == hill_y:
                col = "sage_leaf" if x < 124 else "pine_base"
            elif y < hill_y + 3:
                col = "pine_base"
            else:
                col = "moss_shadow"
            art.put(x, y, col)

    # 3. Tiny distant miniature bamboo silhouettes on far valley hill for atmospheric scale
    for bx, btop in [(92, 20), (95, 22), (111, 21), (114, 23), (129, 22)]:
        for y in range(btop, 32):
            art.put(bx, y, "pine_base" if y % 4 != 0 else "moss_shadow")
        art.put(bx - 1, btop + 1, "sage_leaf")
        art.put(bx + 1, btop + 2, "sage_leaf")

    return art


def make_scenery_bamboo_bg() -> Canvas:
    """180x90 px (1 frame): Tapered mossy shoreline bank + organic curved pond silhouette.
    Leaves far-left & far-right edges organic (NO straight vertical water walls!) so
    render_crystal_clear_spring_water in Rust paints silky crystal-clear water cleanly inside."""
    art = Canvas(180, 90)

    # 1. Lush mossy shoreline bank along y=52..57 (tapered inward x=14..165, open x=52..74 for waterfall)
    for x in range(14, 166):
        if 52 <= x <= 74:
            continue
        bank_top = 52 + int(math.sin(x * 0.09) * 1.4)
        for y in range(bank_top, bank_top + 6):
            if y == bank_top:
                col = "ink_plum"
            elif y == bank_top + 1:
                col = "sprout_tip" if x % 5 < 2 else "sage_leaf"
            elif y == bank_top + 2:
                col = "sage_leaf"
            elif y <= bank_top + 4:
                col = "pine_base"
            else:
                col = "moss_shadow"
            art.put(x, y, col)

    # Subtle shoreline mossy stones anchoring the grassy bank
    for cx, cy, rx, ry in [(24, 55, 5.0, 2.6), (39, 55, 4.8, 2.5), (92, 54, 5.5, 2.8), (119, 55, 6.5, 3.2), (138, 56, 5.5, 2.8)]:
        art.ellipse(cx, cy, rx, ry, "deep_slate")
        art.ellipse(cx - 1.0, cy - 0.5, rx * 0.65, ry * 0.65, "muted_stone")
        for mx in range(int(cx - rx * 0.65), int(cx + rx * 0.55)):
            my = int(cy - ry * 0.55)
            art.put(mx, my, "sprout_tip" if mx < cx else "sage_leaf")
            art.put(mx, my + 1, "pine_base")

    # 2. Organic curved pond silhouette (y=56..86) — Rust crystal-water pass renders silky translucent
    # riverbed, submerged stones & boat shadow directly onto these opaque pond pixels!
    for y in range(56, 87):
        t = (y - 53.0) / 34.0
        left_x = int(round(16.0 - 9.5 * (t ** 0.85) + 1.2 * math.sin(y * 0.30)))
        right_x = int(round(160.0 + 7.5 * (t ** 0.75) + 1.2 * math.cos(y * 0.28)))
        for x in range(max(4, left_x), min(176, right_x + 1)):
            art.put(x, y, "river_mid" if y < 60 else "river_deep")

    return art


def make_scenery_bamboo_dock() -> Canvas:
    """64x48 px (1 frame): Lashed bamboo fishing pier with hemp ropes, bamboo lantern post & mossy karst stone."""
    art = Canvas(64, 48)

    # 1. Three segmented green-bamboo pilings standing in the jade river (y=26..44)
    piling_xs = [8, 27, 44]
    for px in piling_xs:
        for y in range(26, 45):
            is_node = (y in (31, 37))
            if y >= 41:
                art.put(px, y, "pine_base")
                art.put(px + 1, y, "moss_shadow")
                art.put(px + 2, y, "moss_shadow")
                art.put(px + 3, y, "river_deep")
            elif is_node:
                art.put(px, y, "sprout_tip")
                art.put(px + 1, y, "sand_highlight")
                art.put(px + 2, y, "moss_shadow")
                art.put(px + 3, y, "moss_shadow")
            else:
                art.put(px, y, "sage_leaf")
                art.put(px + 1, y, "pine_base")
                art.put(px + 2, y, "pine_base")
                art.put(px + 3, y, "moss_shadow")
        if px != piling_xs[-1]:
            span = (27 - (8 + 4)) if px == 8 else (44 - (27 + 4))
            art.hline(px + 4, 30, span, "pine_base")
            art.hline(px + 4, 31, span, "moss_shadow")

    # 2. Tall segmented Bamboo Lantern Post (x_local=44..47, centered cleanly under lantern at y=5)
    for y in range(6, 22):
        is_node = (y in (11, 16))
        if is_node:
            art.put(44, y, "sprout_tip")
            art.put(45, y, "parchment_mid")
            art.put(46, y, "pine_base")
            art.put(47, y, "moss_shadow")
        else:
            art.put(44, y, "sage_leaf")
            art.put(45, y, "pine_base")
            art.put(46, y, "pine_base")
            art.put(47, y, "moss_shadow")
    # Bamboo top cross-shelf & rope lashings
    art.rect(42, 5, 8, 2, "sage_leaf")
    art.hline(43, 5, 6, "sprout_tip")
    art.hline(42, 7, 8, "moss_shadow")
    art.put(44, 7, "sand_highlight")
    art.put(47, 7, "sand_highlight")
    # Tiny decorative bamboo leaf sprouting off right side of post
    art.put(48, 10, "sage_leaf")
    art.put(49, 9, "sprout_tip")
    art.put(49, 10, "pine_base")

    # 3. Short Bamboo Mooring Post with hemp rope coils (x=8..11, y=14..21)
    for y in range(15, 22):
        art.put(8, y, "sage_leaf")
        art.put(9, y, "pine_base")
        art.put(10, y, "pine_base")
        art.put(11, y, "moss_shadow")
    art.hline(8, 14, 4, "sprout_tip")
    art.hline(7, 17, 6, "parchment_mid")
    art.hline(7, 18, 6, "sand_highlight")
    art.hline(8, 19, 4, "oak_warm")

    # 4. Main Lashed Bamboo Pole Deck (x=4..58, y=20..27 — exact same top y=20 for flush decor placement!)
    for x in range(4, 59):
        is_seam = (x - 4) % 5 == 0
        is_rope = x in (9, 10, 28, 29, 45, 46)
        for y in range(20, 24):
            if is_rope:
                col = "cream_paper" if y == 20 else ("sand_highlight" if y == 21 else "oak_warm")
            elif is_seam:
                col = "moss_shadow"
            elif y == 20:
                col = "sprout_tip" if (x % 5 != 4) else "sage_leaf"
            elif y in (21, 22):
                col = "sage_leaf" if (x % 2 == 0) else "pine_base"
            else:
                col = "pine_base"
            art.put(x, y, col)
    # Side bamboo beam & rope lashings
    art.hline(4, 24, 55, "pine_base")
    art.hline(4, 25, 55, "pine_base")
    art.hline(4, 26, 55, "moss_shadow")
    art.hline(4, 27, 55, "moss_shadow")
    for rx in (9, 28, 45, 54):
        art.put(rx, 24, "sand_highlight")
        art.put(rx, 25, "oak_warm")
        art.put(rx, 26, "cedar_base")

    # 5. Tiny woven bamboo creel basket resting on far-right deck (x=50..57, y=15..20)
    art.rect(50, 15, 8, 6, "oak_warm")
    art.hline(50, 15, 8, "cream_paper")
    art.hline(50, 16, 8, "sand_highlight")
    for wx in range(51, 57, 2):
        art.put(wx, 17, "cedar_base")
        art.put(wx + 1, 18, "cedar_base")
    art.hline(50, 20, 8, "bark_dark")

    # 6. Rounded mossy limestone abutment on far-right (x_local=51..61)
    boulders = [
        (56.5, 31.5, 5.2, 4.4),
        (55.0, 39.5, 6.2, 5.0),
        (58.5, 42.5, 4.2, 3.5),
    ]
    for cx, cy, rx, ry in boulders:
        art.ellipse(cx, cy, rx, ry, "muted_stone")
        art.ellipse(cx + 1.0, cy + 1.0, rx - 0.8, ry - 0.8, "deep_slate")
        art.ellipse(cx - 1.2, cy - 1.2, rx * 0.5, ry * 0.45, "parchment_mid")

    for mx in range(52, 61):
        my = 27 if 54 <= mx <= 58 else 28
        art.put(mx, my, "sage_leaf")
        if mx in (54, 56, 58):
            art.put(mx, my - 1, "sprout_tip")
        art.put(mx, my + 1, "pine_base")
    for mx in range(58, 62):
        art.put(mx, 39, "sage_leaf")
        art.put(mx, 40, "pine_base")

    for x in range(50, 62):
        if art.get(x, 44)[3] == 255:
            art.put(x, 45, "deep_slate")

    art.outline("ink_plum")

    # Water foam wrap hugging piling bases
    for px in piling_xs:
        art.hline(px - 1, 45, 6, "water_foam")
        art.put(px - 2, 45, "river_shallow")
        art.put(px + 5, 45, "river_shallow")
    art.hline(48, 45, 4, "water_foam")
    art.put(47, 45, "river_shallow")

    return art


def make_prop_bamboo_mini_dock() -> Canvas:
    """54x16 px (1 frame): Natural mossy river boulders & lush grass headland for Smart Notch Bottom Edge."""
    c = Canvas(54, 16)

    # Flat-topped mossy boulders forming a cozy natural shoreline ledge (zero dock!)
    boulders = [
        (11.0, 10.5, 8.5, 4.5),
        (27.0, 10.0, 11.5, 4.8),
        (43.0, 10.5, 8.5, 4.5),
    ]
    for cx, cy, rx, ry in boulders:
        c.ellipse(cx, cy, rx, ry, "deep_slate")
        c.ellipse(cx - 1.2, cy - 0.6, rx * 0.72, ry * 0.65, "muted_stone")
        for mx in range(int(cx - rx * 0.75), int(cx + rx * 0.7)):
            c.put(mx, int(cy - ry * 0.65), "sprout_tip" if mx < cx else "sage_leaf")
            c.put(mx, int(cy - ry * 0.40), "sage_leaf" if mx < cx + 2 else "pine_base")
            c.put(mx, int(cy - ry * 0.15), "pine_base")

    # Lush grass blades & tiny wildflowers sprouting along the rocks
    for gx, gy in [(6, 5), (16, 4), (21, 5), (34, 4), (39, 5), (48, 5)]:
        c.put(gx, gy, "sprout_tip")
        c.put(gx, gy + 1, "sage_leaf")
        c.put(gx + 1, gy + 1, "pine_base")
    c.put(18, 5, "cream_paper")
    c.put(37, 5, "coral_fish")

    c.outline("ink_plum")
    return c


def make_scenery_mini_bamboo() -> Canvas:
    """32x22 px (2 frames of 16x22): Lush swaying mini bamboo grove cluster for Top & Side Smart Notches."""
    frames: List[Canvas] = []
    for phase in (0, 1):
        c = Canvas(16, 22)
        dx = 1 if phase == 1 else 0

        # 3 slender segmented stalks
        stalks = [
            (4, 4, 20),
            (8, 2, 20),
            (12, 6, 20),
        ]
        for sx, top_y, bot_y in stalks:
            for y in range(top_y, bot_y):
                bend = dx if y < 10 else 0
                is_node = ((y - top_y) % 5 == 0)
                if is_node:
                    c.put(sx + bend, y, "sprout_tip")
                    c.put(sx + 1 + bend, y, "moss_shadow")
                else:
                    c.put(sx + bend, y, "sage_leaf")
                    c.put(sx + 1 + bend, y, "pine_base")

        # Soft feathery bamboo leaf tufts near top
        leaf_pts = [
            (2 + dx, 4, "sage_leaf"), (3 + dx, 3, "sprout_tip"), (5 + dx, 4, "pine_base"),
            (6 + dx, 2, "sprout_tip"), (7 + dx, 3, "sage_leaf"), (10 + dx, 3, "sage_leaf"), (11 + dx, 2, "sprout_tip"),
            (10 + dx, 7, "pine_base"), (13 + dx, 6, "sprout_tip"), (14 + dx, 7, "sage_leaf"),
            (2, 10, "pine_base"), (3, 9, "sage_leaf"), (13, 11, "sage_leaf"),
        ]
        for lx, ly, col in leaf_pts:
            c.put(lx, ly, col)

        c.outline("ink_plum")
        frames.append(c)

    return assemble_strip(frames)
