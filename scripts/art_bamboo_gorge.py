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
    """180x44 px (1 frame): Towering misty karst gorge pillars + narrow sunlit mist canyon + cliff waterfall."""
    art = Canvas(180, 44)

    # 1. Distant pale-mist karst pillar silhouettes inside the gorge gap (x=36..80)
    far_pillars = [
        (40, 22, 14, 18),
        (56, 18, 12, 22),
        (70, 21, 14, 19),
    ]
    for cx, top_y, width, height in far_pillars:
        hw = width / 2.0
        for y in range(top_y, min(42, top_y + height)):
            frac = (y - top_y) / max(1.0, float(height))
            cur_hw = hw * (0.45 + 0.55 * (frac ** 0.7))
            x0 = int(round(cx - cur_hw))
            x1 = int(round(cx + cur_hw))
            for x in range(max(0, x0), min(180, x1 + 1)):
                if y <= top_y + 2:
                    col = "water_foam" if x < cx else "river_shallow"
                elif frac < 0.55:
                    col = "river_shallow" if x < cx + 1 else "denim_cozy"
                else:
                    col = "denim_cozy" if (x + y) % 3 != 0 else "muted_stone"
                art.put(x, y, col)

    # 2. Dramatic Left Steep Karst Cliff Pillar (x=6..42, towering steeply at x=22)
    left_profile = [
        (6, 38), (9, 26), (13, 14), (17, 7), (22, 5), (27, 8),
        (31, 15), (35, 22), (39, 31), (43, 39),
    ]
    # 3. Dramatic Right Twin Karst Massif (x=76..168, steep misty cliff spires + ledge)
    right_profile = [
        (76, 39), (81, 28), (86, 17), (91, 9), (97, 5), (103, 9),
        (108, 17), (114, 13), (120, 6), (127, 4), (134, 8), (141, 15),
        (148, 12), (154, 18), (160, 27), (166, 36), (170, 40),
    ]

    def fill_cliff(profile: List[tuple[int, int]], ridge_x: int, has_waterfall: bool) -> None:
        for idx in range(len(profile) - 1):
            x0, y0 = profile[idx]
            x1, y1 = profile[idx + 1]
            span = max(1, x1 - x0)
            for x in range(x0, x1 + 1):
                t = (x - x0) / span
                top_y = int(round(y0 + (y1 - y0) * t))
                for y in range(top_y, 41):
                    depth = y - top_y
                    if depth <= 2:
                        # Lush moss & bamboo cap on top of karst cliffs
                        col = "sprout_tip" if (depth == 0 and x % 2 == 0) else (
                            "sage_leaf" if depth <= 1 else "pine_base"
                        )
                    elif x < ridge_x:
                        # Sunlit misty limestone face
                        col = "muted_stone" if ((x + y) % 4 != 0) else "denim_cozy"
                        if depth <= 6 and x % 3 == 0:
                            col = "pine_base"
                    else:
                        # Deep shadowed cliff facet with vertical karst fissures
                        col = "deep_slate" if (x % 5 != 0) else "river_deep"
                        if depth <= 5 and x % 4 == 0:
                            col = "moss_shadow"
                    art.put(x, y, col)

        if has_waterfall:
            # Thin serene silver waterfall cascading down the right karst notch (x=107..110)
            for y in range(17, 40):
                art.put(107, y, "river_shallow")
                art.put(108, y, "water_foam" if y % 3 != 0 else "cream_paper")
                art.put(109, y, "water_foam" if (y + 1) % 3 != 0 else "river_shallow")
                if y >= 36:
                    art.put(106, y, "water_foam")
                    art.put(110, y, "water_foam")

    fill_cliff(left_profile, 22, False)
    fill_cliff(right_profile, 127, True)

    # 4. Hanging fern / moss tufts along karst ledges
    for (cx, cy, rx, ry) in [
        (16, 15, 4.5, 2.2),
        (28, 17, 4.0, 2.0),
        (95, 14, 5.2, 2.4),
        (125, 12, 6.0, 2.6),
        (146, 20, 5.0, 2.2),
    ]:
        art.ellipse(cx, cy, rx, ry, "pine_base")
        art.ellipse(cx - 0.8, cy - 0.5, rx * 0.65, ry * 0.55, "sage_leaf")
        art.put(int(cx - 1), int(cy - 1), "sprout_tip")

    art.outline("ink_plum")

    # Trim bottom 4px cleanly so cliff base merges behind banks
    for x in range(180):
        for y in range(40, 44):
            art.put(x, y, (0, 0, 0, 0))

    return art


def _gorge_bend_bounds(y: int) -> tuple[int, int]:
    """Match Riverbank's foreground waterline join at y=55 while curving gracefully out of the bamboo gorge."""
    t = max(0.0, min(1.0, (y - 46.0) / 9.0))
    center = 54.0 + 8.0 * (t ** 1.15) - 2.0 * math.sin(t * math.pi)
    half_w = 7.0 + 31.0 * (t ** 1.28)
    return int(round(center - half_w)), int(round(center + half_w))


def make_scenery_bamboo_bg() -> Canvas:
    """180x90 px (1 frame): Terraced mossy limestone gorge banks & jade river channel."""
    art = Canvas(180, 90)

    # 1. Distant jade-mist river channel emerging from gorge (y=46..55)
    for y in range(46, 56):
        xl, xr = _gorge_bend_bounds(y)
        span = max(1, xr - xl)
        for x in range(xl - 1, xr + 2):
            if 0 <= x < 180:
                if y <= 47:
                    col = "water_foam" if ((x - xl) % 4 < 3) else "river_shallow"
                elif y <= 50:
                    col = "river_shallow" if ((x + y) % 5 != 0) else "water_foam"
                elif y <= 52:
                    col = "river_shallow" if (xl + span * 0.16 <= x <= xr - span * 0.16) else "river_mid"
                else:
                    col = "river_mid" if ((x + y) % 7 != 0) else "river_shallow"
                art.put(x, y, col)

    # 2. Left steep terraced mossy limestone bank (x=4..47)
    for y in range(43, 58):
        bend_xl, _ = _gorge_bend_bounds(min(y, 55))
        outer_x = int(round(10.0 - 5.5 * min(1.0, (y - 43) / 12.0)))
        for x in range(outer_x, bend_xl + 1):
            t_in = (x - outer_x) / max(1.0, (bend_xl - outer_x))
            crest_y = int(round(44.0 + 6.0 * (t_in ** 1.25) - 1.5 * math.sin(t_in * math.pi)))
            if y < crest_y:
                continue
            depth = y - crest_y
            if depth == 0:
                col = "sprout_tip" if x % 2 == 0 else "sage_leaf"
            elif depth <= 2:
                col = "sage_leaf" if (x + y) % 3 != 0 else "pine_base"
            elif depth <= 4:
                col = "pine_base" if x % 3 != 0 else "moss_shadow"
            else:
                # Terraced stone cliff underside
                col = "muted_stone" if (depth == 5 and x % 4 != 0) else "deep_slate"
            art.put(x, y, col)

    # Lower-left rocky gorge wall backing (x=4..16, y=55..85)
    for y in range(55, 86):
        t = (y - 55) / 30.0
        xl = int(round(6.0 - 2.0 * math.sin(t * math.pi)))
        xr = int(round(17.0 - 4.0 * t))
        for x in range(xl, xr + 1):
            if x == xl:
                col = "sage_leaf" if y < 64 else "pine_base"
            elif x <= xl + 4:
                col = "moss_shadow" if (y % 3 != 0) else "muted_stone"
            else:
                col = "deep_slate"
            art.put(x, y, col)

    # 3. Right mossy bamboo terrace & limestone cliff base (x=bend_xr..174)
    for y in range(43, 58):
        _, bend_xr = _gorge_bend_bounds(min(y, 55))
        outer_x = int(round(166.0 + 7.0 * min(1.0, (y - 43) / 12.0)))
        for x in range(bend_xr, outer_x + 1):
            t_in = (x - bend_xr) / max(1.0, (outer_x - bend_xr))
            crest_y = int(round(49.0 - 5.2 * math.sin(t_in * math.pi * 0.85) - 1.5 * math.cos(t_in * math.pi * 2.0)))
            if y < crest_y:
                continue
            depth = y - crest_y
            if depth == 0:
                col = "sprout_tip" if x % 2 == 0 else "sage_leaf"
            elif depth <= 2:
                col = "sage_leaf" if (x + y) % 3 != 0 else "pine_base"
            elif depth <= 4:
                col = "moss_shadow" if x % 3 == 0 else "pine_base"
            else:
                col = "muted_stone" if (depth == 5 and x % 3 != 0) else "deep_slate"
            art.put(x, y, col)

    # 4. Stepped mossy limestone gorge boulders along shoreline
    stones = [
        (16, 53, 5.4, 3.0),
        (28, 52, 4.6, 2.6),
        (93, 52, 5.0, 2.8),
        (106, 50, 5.8, 3.2),
        (122, 50, 5.4, 3.2),
        (138, 49, 5.8, 3.4),
        (154, 49, 5.5, 3.2),
        (165, 50, 5.4, 3.4),
    ]
    for cx, cy, rx, ry in stones:
        art.ellipse(cx, cy, rx, ry, "muted_stone")
        art.ellipse(cx + 1, cy + 1, rx - 0.8, ry - 0.6, "deep_slate")
        art.ellipse(cx - 1.2, cy - 1.0, rx * 0.52, ry * 0.48, "water_foam" if cx == 106 else "parchment_mid")
        for mx in range(int(cx - rx * 0.55), int(cx + rx * 0.45)):
            my = int(cy - ry * 0.65)
            art.put(mx, my, "sage_leaf")
            if mx % 2 == 0:
                art.put(mx, my - 1, "sprout_tip")
            art.put(mx, my + 1, "pine_base")

    art.outline("ink_plum")

    # Seamless waterline join at y=55
    bend_xl, bend_xr = _gorge_bend_bounds(55)
    for x in range(bend_xl, bend_xr + 1):
        art.put(x, 55, "river_mid")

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
    """54x16 px (1 frame): Lashed green bamboo mini-deck for the Bottom Full-Taskbar Promenade Notch."""
    c = Canvas(54, 16)

    # Support bamboo pilings
    for px in (5, 25, 44):
        for y in range(7, 15):
            c.put(px, y, "sage_leaf")
            c.put(px + 1, y, "pine_base")
            c.put(px + 2, y, "moss_shadow")
        c.put(px, 10, "sprout_tip")

    # Main horizontal lashed bamboo deck (x=2..51, y=3..7)
    for x in range(2, 52):
        is_rope = x in (6, 26, 45)
        is_seam = (x - 2) % 5 == 0
        for y in range(3, 7):
            if is_rope:
                col = "cream_paper" if y == 3 else ("sand_highlight" if y == 4 else "oak_warm")
            elif is_seam:
                col = "moss_shadow"
            elif y == 3:
                col = "sprout_tip"
            elif y == 4:
                col = "sage_leaf"
            else:
                col = "pine_base"
            c.put(x, y, col)
    c.hline(2, 7, 50, "moss_shadow")

    # Tiny bamboo mooring post on left end
    for y in range(1, 5):
        c.put(4, y, "sage_leaf")
        c.put(5, y, "pine_base")
    c.put(4, 1, "sprout_tip")
    c.hline(3, 3, 4, "sand_highlight")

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
