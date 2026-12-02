"""Hand-crafted modular pixel art for Biome 5: Frostpine Valley (Lembah Pinus Salju).

Includes (20 modular assets):
- 8 iconic winter & alpine stream species (16x16, 1 frame each, facing LEFT)
- 3 animated cozy winter wildlife sprites:
  * wildlife_snow_capybara (20x16, 4f) — Pettable Capybara with Golden Yuzu soaking in warm spring pocket
  * wildlife_shima_enaga   (14x12, 4f) — Pettable Hokkaido snow fairy bird perched on right alpine pine
  * wildlife_winter_duck   (12x10, 4f) — Cozy white-and-slate winter grebe/duck gliding on mirror stream
- 5 multi-layer 180x135 Frostpine Valley diorama planes (enabling live 4-plane translucent mist in Rust!):
  * scenery_frostpine_far   (180x135, 1f) — Plane 1: Sculpted Alpine Snow Peaks & Winter Cloudbank
  * scenery_frostpine_trees (180x135, 1f) — Plane 2: Far Frosted Valley Treeline
  * scenery_frostpine_mid   (180x135, 1f) — Plane 3: Midground Misty Spruce Grove & Far Center Islet
  * scenery_frostpine_hero  (180x135, 1f) — Plane 4A: Ultra-Lush Hero Snow Spruces & Right Windswept Pine
  * scenery_frostpine_fg    (180x135, 1f) — Plane 4B: Curved S-Peninsulas, Golden Reeds, 3D Snow Boulders,
                                            Cedar Angler Log, Floating Yuzu & Frosted Foreground Reeds
- 4 Smart Notch winter props & exclusive Cozy Bundle decor:
  * scenery_mini_frostpine (16x22, 2f) — Swaying snow-dusted mini spruce (WORLD emblem & Smart Notch)
  * scenery_snow_bush      (24x16, 2f) — Swaying snow-capped evergreen shrub (Smart Notch)
  * prop_frost_mini_dock   (54x16, 1f) — Snow-dusted cedar dock (Smart Notch)
  * decor_yuzu_tub         (16x16, 1f) — Steaming Cedar Yuzu Tub (Frostpine Bundle exclusive reward)

Strict Cozy Riverbank 24 palette & hard binary alpha (0 or 255).
"""

from __future__ import annotations
import math
import random
from typing import List
from palette import Canvas, assemble_strip

W, H = 180, 135
WATER_Y = 77


# =============================================================================
# A. 8 ICONIC WINTER & ALPINE SPECIES (16x16 px, 1 frame each, facing LEFT)
# =============================================================================

def make_fish_ice_minnow() -> Canvas:
    """Common: Crisp translucent glacial-blue winter minnow with frosty pearl belly."""
    grid = [
        "................",
        "................",
        "................",
        "......KKK.......",
        ".....KwwwK......",
        "...KKrwwwrK..KK.",
        "..KrwwWWWwwKKwK.",
        ".KrKwwWWPPWWKrK.",
        ".KrwWWPPPPWWKrK.",
        "..KKPPPPPPKKKwK.",
        "....KKKKKK...KK.",
        "......KwK.......",
        ".......K........",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(3, 7, "ink_plum")
    c.put(4, 6, "cream_paper")
    return c


def make_fish_snow_smelt() -> Canvas:
    """Common: Slender silvery-cream Japanese Wakasagi snow smelt with delicate forked tail."""
    grid = [
        "................",
        "................",
        "................",
        "................",
        "......KKKK......",
        "...KKKWWWWKK..KK",
        "..KWWPPPPPPWK.Kw",
        ".KWKWWPPPPPPKKWK",
        ".KWWPPPPWWWWKWWK",
        "..KKKWWWWWKKK.Kw",
        ".....KKKKK....KK",
        "................",
        "................",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(3, 7, "ink_plum")
    c.put(6, 7, "river_shallow")
    c.put(9, 7, "river_shallow")
    return c


def make_fish_frost_dace() -> Canvas:
    """Common: Plump pine-frosted mountain stream dace with pale cream flanks."""
    grid = [
        "................",
        "................",
        ".....KKKK.......",
        "....KGGGGK......",
        "..KKGLLLLGK..KK.",
        ".KGGLLWWLLGKKGK.",
        "KGKGLWWWWPPGKwK.",
        "KGGLWWPPPPWWKwK.",
        ".KWWPPPPPPWWKGK.",
        "..KKWWPPWWKK.KK.",
        "....KKKKKK......",
        "......KwK.......",
        "................",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(2, 6, "ink_plum")
    c.put(3, 5, "cream_paper")
    return c


def make_fish_glacier_crayfish() -> Canvas:
    """Uncommon: Frost-blue alpine glacier crayfish with bright coral-tipped pincers."""
    grid = [
        "................",
        "................",
        "..KK............",
        ".KffK...KKKK....",
        "KffKK.KKrwwrKK..",
        ".KK.KKrrWWWWrrK.",
        "..KDrKrrWWwwrrKK",
        ".KKrrDrrwwwwrDrK",
        "KffKK.KKrrrrKKwK",
        ".KffK...KDDK..KK",
        "..KK...K.K.K....",
        "................",
        "................",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(5, 6, "ink_plum")
    c.put(8, 5, "cream_paper")
    return c


def make_fish_alpine_char() -> Canvas:
    """Uncommon: Iconic Arctic Char — deep slate-pine back, fiery coral winter belly & snow spots."""
    grid = [
        "................",
        "................",
        ".....KKKKK......",
        "....KRRRRRK.....",
        "..KKRRgPgRRKK.KK",
        ".KRRgRRgRRPgKKRK",
        "KRKRRPgrRRffKRTK",
        "KRRfffPfffffKTTK",
        ".KffTTTTTTffKRTK",
        "..KKTTPPTTKK..KK",
        "....KKKKKK......",
        ".....KTTK.......",
        "................",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(2, 6, "ink_plum")
    c.put(3, 5, "honey_glow")
    return c


def make_fish_winter_grayling() -> Canvas:
    """Rare: Majestic Arctic Grayling with towering iridescent glacial-gold sail dorsal fin."""
    grid = [
        "................",
        ".....KKKKK......",
        "....KDHWHwK.....",
        "...KDwHwDwDK....",
        "..KKDDDDDDwKK.KK",
        ".KDDwwWWWWwwKKDK",
        "KDKDwWWPPWWwKKwK",
        "KDDwWWPPPPWWKDK.",
        ".KwwWPPPPWWwKKwK",
        "..KKwwwwwwKK..KK",
        "....KKKKKK......",
        ".....KDDK.......",
        "................",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(2, 6, "ink_plum")
    c.put(3, 5, "honey_glow")
    return c


def make_fish_aurora_trout() -> Canvas:
    """Rare: Shimmering boreal Aurora Trout with glowing sage-gold-cyan northern lights ribbon."""
    grid = [
        "................",
        "................",
        ".....KKKKK......",
        "....KwwLwwK.....",
        "..KKRwwLllwKK.KK",
        ".KRRwLlHHlLwKKwK",
        "KRKwLHWWPPHwKRLK",
        "KRRwLllWWllwKHLK",
        ".KwwrRWWWWwwKRLK",
        "..KKRRWWPPRK..KK",
        "....KKKKKK......",
        ".....KwHK.......",
        "................",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(2, 6, "ink_plum")
    c.put(3, 5, "honey_glow")
    return c


def make_fish_celestial_sturgeon() -> Canvas:
    """Mythic: Legendary Frost Spirit Sturgeon with armored diamond snow-scutes & golden crest."""
    grid = [
        "................",
        ".........KK.....",
        "....KKK.KHHK..KK",
        "..KKHWWKHWWK.KHK",
        ".KWWPWwWWPWwKWWK",
        "KWKPWWRWWPWWKKPK",
        "KWWwRRWWWWwWKPWK",
        ".KHWWPPPPWWwKWWK",
        "..KKHWWPPWWKKHKK",
        ".K.H.KKKKKK..KK.",
        "..K...KWWK......",
        "................",
        "................",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(2, 5, "ink_plum")
    c.put(3, 4, "amber_gold")
    c.put(1, 7, "honey_glow")
    return c


# =============================================================================
# B. 3 ANIMATED COZY WINTER WILDLIFE SPRITES
# =============================================================================

def make_wildlife_snow_capybara() -> Canvas:
    """20x16, 4 frames: Pettable Capybara with Golden Yuzu orange soaking in warm spring pocket!
    f0: serene soak | f1: blissful closed-eye blush | f2: gentle bob + ripple | f3: yuzu wiggle + wink.
    """
    frames: List[Canvas] = []
    # Frame 0: Calm cozy eyes open, golden yuzu balanced neatly on head
    f0 = [
        ".........GG.........",
        "........KAAK........",
        ".......KAHAAK.......",
        "........KAAK........",
        "......KKKKKKKK......",
        "....KKOOOOOOOOOKK...",
        "...KOBOOOOOOONOOOK..",
        "..KOKOOOOOOONKNOOK..",
        "..KOCOOOOOOBOONOOK..",
        "..KCOCOOOOOfONOBBK..",
        "..KOCCOOOOOOOOOKK...",
        "..KOCCCCOOOOOOCK....",
        ".WWKCCCCCCCCCCKWW...",
        "W..WWWWWWWWWWWW..W..",
        "....................",
        "....................",
    ]
    # Frame 1: Blissful closed-eye smile ("u_u" cozy hot-spring expression!) + extra rosy blush
    f1 = [
        ".........GG.........",
        "........KAAK........",
        ".......KAHAAK.......",
        "........KAAK........",
        "......KKKKKKKK......",
        "....KKOOOOOOOOOKK...",
        "...KOBOOOOOOONOOOK..",
        "..KOKOOOOOOONNNOOK..",
        "..KOCOOOOOOBKKNOOK..",
        "..KCOCOOOOOffNOBBK..",
        "..KOCCOOOOOOOOOKK...",
        "..KOCCCCOOOOOOCK....",
        "WW.KCCCCCCCCCCK.WW..",
        "..WWWWWWWWWWWWWW....",
        "....................",
        "....................",
    ]
    # Frame 2: Gentle buoyant bob down 1px + sparkling warm water ring
    f2 = [
        "....................",
        ".........GG.........",
        "........KAAK........",
        ".......KAHAAK.......",
        "........KAAK........",
        "......KKKKKKKK......",
        "....KKOOOOOOOOOKK...",
        "...KOBOOOOOOONOOOK..",
        "..KOKOOOOOOONKNOOK..",
        "..KOCOOOOOOBOONOOK..",
        "..KCOCOOOOOfONOBBK..",
        "..KOCCOOOOOOOOOKK...",
        "WWWKCCCCCCCCCCKWWW..",
        ".W..WWWWWWWWWW..W...",
        "....................",
        "....................",
    ]
    # Frame 3: Happy head bob + yuzu leaf shimmer + cozy closed-eye smile
    f3 = [
        "........G.G.........",
        "........KAAK........",
        ".......KAHAAK.......",
        "........KAAK........",
        "......KKKKKKKK......",
        "....KKOOOOOOOOOKK...",
        "...KOBOOOOOOONOOOK..",
        "..KOKOOOOOOONNNOOK..",
        "..KOCOOOOOOBKKNOOK..",
        "..KCOCOOOOOffNOBBK..",
        "..KOCCOOOOOOOOOKK...",
        "..KOCCCCOOOOOOCK....",
        ".WWKCCCCCCCCCCKWW...",
        "W.WW..WWWWWW..WW.W..",
        "....................",
        "....................",
    ]
    for g in (f0, f1, f2, f3):
        c = Canvas(20, 16)
        c.blit_grid(g)
        frames.append(c)
    return assemble_strip(frames)


def make_wildlife_shima_enaga() -> Canvas:
    """14x12, 4 frames: Iconic Hokkaido snow fairy bird perched on the right alpine pine!
    f0: plump bean idle | f1: cute head tilt | f2: fluffy winter puff | f3: tiny wing chirp flutter.
    """
    frames: List[Canvas] = []
    f0 = [
        "..............",
        "....KKKKK.....",
        "...KPPPPPK....",
        "..KPPKPPKPK...",
        "..KPfPKPfPK...",
        "..KPPPPPPPK...",
        "..KWPPPPPWKK..",
        "...KWWWWWKSKK.",
        "....KKKKK..KK.",
        ".....K..K.....",
        "..............",
        "..............",
    ]
    f1 = [
        "..............",
        ".....KKKKK....",
        "....KPPPPPK...",
        "...KPPKPPKPK..",
        "...KPfPKPfPK..",
        "..KPPPPPPPK...",
        "..KWPPPPPWKK..",
        "...KWWWWWKSKK.",
        "....KKKKK..KK.",
        ".....K..K.....",
        "..............",
        "..............",
    ]
    f2 = [
        "..............",
        "....KKKKK.....",
        "..KKPPPPPKK...",
        ".KPPPKPPKPPK..",
        ".KPPfPKPfPPK..",
        ".KPPPPPPPPPK..",
        "..KWPPPPPWKK..",
        "...KWWWWWKSKK.",
        "....KKKKK..KK.",
        ".....K..K.....",
        "..............",
        "..............",
    ]
    f3 = [
        "....KKKKK.....",
        "...KPPPPPK....",
        "..KPPKPPKPK...",
        "..KPfPKPfPK...",
        ".KKPPPPPPPKK..",
        "KWWPPPPPPPWKK.",
        ".KKKWWWWWKSKK.",
        "....KKKKK..KK.",
        ".....K..K.....",
        "..............",
        "..............",
        "..............",
    ]
    for g in (f0, f1, f2, f3):
        c = Canvas(14, 12)
        c.blit_grid(g)
        frames.append(c)
    return assemble_strip(frames)


def make_wildlife_winter_duck() -> Canvas:
    """12x10, 4 frames: Cozy white-and-slate winter grebe/duck gliding on the mirror stream."""
    frames: List[Canvas] = []
    f0 = [
        "............",
        "...KK.......",
        "..KPPK......",
        "..KKPK......",
        ".KPPPPKK....",
        ".KSSPPPK....",
        "..KKKKK.....",
        ".WWWWWWW....",
        "............",
        "............",
    ]
    f1 = [
        "............",
        "....KK......",
        "...KPPK.....",
        "...KKPK.....",
        ".KPPPPKK....",
        ".KSSPPPK....",
        "..KKKKK.....",
        "W.WWWWW.W...",
        "............",
        "............",
    ]
    f2 = [
        "............",
        "............",
        "...KK.......",
        "..KPPK......",
        "..KKPK......",
        ".KPPPPKK....",
        ".KSSPPPK....",
        ".WWWWWWW....",
        "............",
        "............",
    ]
    f3 = [
        "............",
        "...KK.......",
        "..KPPK......",
        "..KKPK......",
        ".KPPPPKK....",
        ".KSSPPPK....",
        "..KKKKK.....",
        "..WWWWWWW...",
        "............",
        "............",
    ]
    for g in (f0, f1, f2, f3):
        c = Canvas(12, 10)
        c.blit_grid(g)
        frames.append(c)
    return assemble_strip(frames)


# =============================================================================
# C. 5 MULTI-LAYER 180x135 FROSTPINE VALLEY DIORAMA PLANES (EXACT V5 APPROVED ART!)
# =============================================================================

def _draw_bezier_branch(
    cv: Canvas, p0, p1, p2, w0: float, w2: float, c_dark: str, c_mid: str, c_lit: str, steps: int = 32
):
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
            if abs(k) <= r + 0.25:
                facing_up = py < y or px > x
                if facing_up and abs(k) >= max(0.0, r - 0.85):
                    col = c_lit
                elif k == 0 or abs(k) < r * 0.55:
                    col = c_mid
                else:
                    col = c_dark
                cv.put(px, py, col)


def _draw_lush_snow_spruce(
    cv: Canvas, bx: int, by: int, height: int, half_w: int, rng: random.Random, depth: str = "near"
):
    """Daylight base sprite generator (Rust dynamically applies TimeOfDay tint!)."""
    if depth == "far":
        c_deep = "denim_cozy"
        c_dk = "river_mid"
        c_mid = "river_shallow"
        c_hi = "water_foam"
        c_sn_sh = "water_foam"
        c_sn = "cream_paper"
    elif depth == "mid":
        c_deep = "deep_slate"
        c_dk = "river_deep"
        c_mid = "denim_cozy"
        c_hi = "river_mid"
        c_sn_sh = "river_shallow"
        c_sn = "water_foam"
    else:
        c_deep = "ink_plum"
        c_dk = "moss_shadow"
        c_mid = "river_deep"
        c_hi = "pine_base"
        c_sn_sh = "water_foam"
        c_sn = "cream_paper"

    top_y = by - height

    if depth == "near":
        tw = max(2, half_w // 6)
        cv.rect(bx - tw, by - 7, tw * 2 + 1, 8, "bark_dark")
        cv.vline(bx, by - 7, 8, "cedar_base")

    # 1. Lush solid evergreen core
    for i in range(height):
        y = top_y + i
        if y < 2 or y >= H - 2:
            continue
        prog = i / float(max(1, height - 1))
        base_w = half_w * (0.12 + 0.88 * (prog ** 0.78))
        swell = 0.88 + 0.18 * math.sin(i * 0.72 + bx * 0.3)
        w = int(round(base_w * swell))
        if i == 0:
            w = 0
        elif i == 1:
            w = 1
        for dx in range(-w, w + 1):
            x = bx + dx
            if x < 1 or x >= W - 1:
                continue
            if abs(dx) == w and i > 3 and rng.random() < 0.28:
                continue
            sun = dx / float(max(1, w))
            clump = math.sin(x * 0.55 + y * 0.35) + 0.5 * math.cos(x * 0.28 - y * 0.62)
            if sun > 0.28 and clump > -0.1:
                col = c_hi
            elif sun > -0.18 and clump > -0.35:
                col = c_mid
            elif sun > -0.58 or clump > 0.25:
                col = c_dk
            else:
                col = c_deep
            cv.put(x, y, col)

    # 2. Overlapping cascading scalloped evergreen boughs + pillowy snow cushions
    tier_step = 4 if depth == "far" else 5
    y_tier = top_y + 3
    tier_idx = 0
    while y_tier < by - 3:
        prog = (y_tier - top_y) / float(max(1, height))
        span = max(2, int(round(half_w * (0.20 + 0.86 * (prog ** 0.80)))))
        n_tufts = 3 if span < 7 else (4 if span < 12 else 5)
        for j in range(n_tufts):
            u = (j / float(max(1, n_tufts - 1))) * 2.0 - 1.0
            tx = bx + int(round(u * span * 0.88)) + rng.randint(-1, 1)
            droop = int(round((abs(u) ** 1.3) * (2.6 if depth == "near" else 1.8)))
            ty = y_tier + droop + (tier_idx % 2)
            rx = max(2, int(round(span * 0.34)) + rng.randint(0, 1))
            ry = max(2, 2 if depth == "far" else rng.randint(2, 3))

            for dy in range(-ry, ry + 2):
                for dx in range(-rx, rx + 1):
                    d = (dx / float(rx)) ** 2 + (dy / float(ry + 0.4)) ** 2
                    if d > 1.05:
                        continue
                    px, py = tx + dx, ty + dy
                    if px < 1 or px >= W - 1 or py < 2 or py >= by + 1:
                        continue
                    if d > 0.82 and rng.random() < 0.28:
                        continue
                    if dy >= ry:
                        col = c_deep
                    elif dy >= ry - 1:
                        col = c_dk if u < 0.2 else c_mid
                    elif u > -0.1 and dx >= 0:
                        col = c_hi if rng.random() < 0.65 else c_mid
                    else:
                        col = c_mid if rng.random() < 0.55 else c_dk
                    cv.put(px, py, col)

            snow_chance = 0.82 if u >= -0.35 else 0.52
            if depth == "far":
                snow_chance = 0.65
            if rng.random() < snow_chance:
                srx = max(1, rx - (0 if u > 0 else 1))
                sry = 1 if (ry <= 2 or depth == "far") else 2
                snow_y = ty - ry + 1
                for dy in range(-sry + 1, sry + 1):
                    for dx in range(-srx, srx + 1):
                        if (dx / float(max(1, srx))) ** 2 + (dy / float(max(1, sry))) ** 2 > 1.05:
                            continue
                        px, py = tx + dx, snow_y + dy
                        if px < 1 or px >= W - 1 or py < 2 or py >= by - 2:
                            continue
                        col = c_sn if (dy <= 0 and (u > -0.25 or dx > 0)) else c_sn_sh
                        cv.put(px, py, col)

        y_tier += tier_step + (1 if (depth == "near" and prog > 0.55 and rng.random() < 0.4) else 0)
        tier_idx += 1

    if top_y >= 2:
        cv.put(bx, top_y, c_sn)
        cv.put(bx, top_y + 1, c_sn)
        cv.put(bx - 1, top_y + 2, c_dk)
        cv.put(bx + 1, top_y + 2, c_sn_sh)


def _draw_snowy_pine_bush(cv: Canvas, cx: int, cy: int, rx: int, ry: int, depth: str = "near"):
    c_deep = "ink_plum" if depth == "near" else "deep_slate"
    c_dk = "moss_shadow" if depth == "near" else "river_deep"
    c_hi = "pine_base" if depth == "near" else "denim_cozy"
    c_sn = "cream_paper"
    c_sn_sh = "water_foam"

    for dy in range(-ry, ry + 1):
        for dx in range(-rx, rx + 1):
            d = (dx / float(max(1, rx))) ** 2 + (dy / float(max(1, ry))) ** 2
            if d > 1.0 + 0.14 * math.sin(dx * 0.8 + dy):
                continue
            px, py = cx + dx, cy + dy
            if px < 1 or px >= W - 1 or py < 2 or py >= H - 2:
                continue
            if dy < -ry * 0.25:
                col = c_sn if (dx >= -1 or dy < -ry * 0.55) else c_sn_sh
            elif dy < ry * 0.25:
                col = c_hi if dx > 0 else c_dk
            else:
                col = c_dk if dy < ry * 0.65 else c_deep
            cv.put(px, py, col)


def _draw_sculpted_snow_boulder(cv: Canvas, cx: int, cy: int, rx: int, ry: int):
    for dy in range(-ry, ry + 1):
        for dx in range(-rx, rx + 1):
            nx = dx / max(1.0, float(rx))
            ny = dy / max(1.0, float(ry))
            ang = math.atan2(ny, nx)
            facet = 0.09 * math.sin(ang * 3.0 + cx) + 0.05 * math.cos(ang * 5.0 - cy)
            d = math.sqrt(nx * nx + (ny * (0.92 if dy < 0 else 1.15)) ** 2) + facet
            if d > 1.0:
                continue
            x, y = cx + dx, cy + dy
            if x < 2 or x > W - 3 or y > H - 2:
                continue
            if d > 0.87 and (dy > 0 or dx < -rx * 0.35):
                col = "ink_plum"
            else:
                lit = nx * 0.45 - ny * 0.72 + (0.14 * math.sin((x - y) * 0.45))
                if ny < -0.22 and d < 0.92:
                    col = "cream_paper" if (lit > 0.25 or ny < -0.58) else "water_foam"
                elif lit > 0.32:
                    col = "muted_stone"
                elif lit > -0.18:
                    col = "deep_slate"
                else:
                    col = "ink_plum"
            cv.put(x, y, col)


def _draw_lush_windswept_pine(cv: Canvas, tx: int, base_y: int, rng: random.Random):
    _draw_bezier_branch(
        cv,
        (tx + 0.5, base_y),
        (tx - 0.5, base_y - 30),
        (tx + 1.0, 15.0),
        3.4,
        1.2,
        "ink_plum",
        "bark_dark",
        "cedar_base",
        steps=44,
    )

    limbs = [
        ((tx, 22), (tx - 7, 21), (tx - 13, 24)),
        ((tx + 1, 21), (tx + 6, 20), (tx + 12, 23)),
        ((tx, 31), (tx - 9, 32), (tx - 18, 35)),
        ((tx + 1, 30), (tx + 7, 30), (tx + 14, 33)),
        ((tx, 41), (tx - 11, 42), (tx - 20, 45)),
        ((tx + 1, 40), (tx + 8, 41), (tx + 15, 44)),
        ((tx, 52), (tx - 9, 53), (tx - 16, 56)),
        ((tx + 1, 50), (tx + 7, 51), (tx + 13, 54)),
        ((tx, 61), (tx - 6, 62), (tx - 11, 64)),
    ]
    for p0, p1, p2 in limbs:
        _draw_bezier_branch(cv, p0, p1, p2, 1.9, 0.8, "ink_plum", "bark_dark", "cedar_base", steps=18)
        for step in range(2, 18, 2):
            t = step / 17.0
            mt = 1.0 - t
            lx = int(round(mt * mt * p0[0] + 2 * mt * t * p1[0] + t * t * p2[0]))
            ly = int(round(mt * mt * p0[1] + 2 * mt * t * p1[1] + t * t * p2[1]))
            for dy in range(-3, 4):
                for dx in range(-3, 4):
                    if dx * dx + dy * dy > 8 or rng.random() < 0.22:
                        continue
                    px, py = lx + dx, ly + dy
                    if px < 1 or px >= W - 1 or py < 2:
                        continue
                    if dy <= -2:
                        col = "cream_paper" if rng.random() > 0.25 else "water_foam"
                    elif dy == -1:
                        col = "water_foam" if rng.random() < 0.65 else "pine_base"
                    elif dy == 0:
                        col = "pine_base" if rng.random() < 0.55 else "denim_cozy"
                    elif dy == 1:
                        col = "moss_shadow"
                    else:
                        col = "ink_plum"
                    cv.put(px, py, col)
            if step % 5 == 2 and rng.random() < 0.55:
                cv.put(lx, ly + 4, "water_foam")

    for cx, cy, rx, ry in [(tx + 1, 14, 6, 4), (tx - 4, 17, 5, 3), (tx + 6, 17, 5, 3), (tx + 1, 19, 8, 3)]:
        for dy in range(-ry, ry + 1):
            for dx in range(-rx, rx + 1):
                if (dx / float(rx)) ** 2 + (dy / float(ry)) ** 2 <= 1.0 and rng.random() > 0.10:
                    col = "cream_paper" if dy <= -1 else ("water_foam" if dy == 0 else ("pine_base" if dx > 0 else ("moss_shadow" if dy == 1 else "ink_plum")))
                    cv.put(cx + dx, cy + dy, col)


def make_scenery_frostpine_far() -> Canvas:
    """Plane 1 (180x135): Sculpted snow-draped alpine peaks & billowing winter clouds."""
    cv = Canvas(W, H)
    cloud_domes = [
        (54, 54, 16), (76, 43, 21), (100, 46, 22), (124, 44, 20), (144, 45, 16)
    ]
    for cx, cy, rad in cloud_domes:
        for dy in range(-rad, 36):
            y = cy + dy
            if y < 18 or y > WATER_Y + 2:
                continue
            span = int(round(math.sqrt(max(0, rad * rad - dy * dy)))) if dy < 0 else int(rad * 0.96)
            for xx in range(max(24, cx - span), min(W - 22, cx + span)):
                if dy < -5:
                    cv.put(xx, y, "cream_paper")
                elif dy < 6:
                    band = math.sin(xx * 0.17 + y * 0.23)
                    cv.put(xx, y, "cream_paper" if band > -0.25 else "water_foam")
                else:
                    cv.put(xx, y, "water_foam")

    ridge_profile = {}
    for xx in range(34, W - 26):
        h1 = 27.0 * math.exp(-((xx - 68) / 24.0) ** 2)
        h2 = 36.0 * math.exp(-((xx - 102) / 27.0) ** 2)
        h3 = 28.0 * math.exp(-((xx - 134) / 22.0) ** 2)
        crag = 2.4 * math.sin(xx * 0.16 + 0.5) + 1.4 * math.cos(xx * 0.31) + 0.8 * math.sin(xx * 0.55)
        elev = max(h1, h2, h3) + crag
        if elev < 5.0:
            continue
        ridge_profile[xx] = int(round(WATER_Y - elev))

    for xx, ry in ridge_profile.items():
        ry_l = ridge_profile.get(xx - 2, ry + 2)
        ry_r = ridge_profile.get(xx + 2, ry + 2)
        slope = (ry_r - ry_l) * 0.25
        for yy in range(max(26, ry), WATER_Y + 2):
            dy = yy - ry
            couloir = math.sin((xx - dy * 0.65) * 0.24) + 0.45 * math.cos((xx + dy * 0.4) * 0.17)
            if dy < 3:
                col = "cream_paper"
            elif slope > 0.12:
                col = "cream_paper" if (dy < 14 and couloir > -0.35) else ("water_foam" if couloir > -0.55 else "river_shallow")
            elif slope < -0.18:
                col = "water_foam" if (dy < 7 or couloir > 0.45) else "river_shallow"
            else:
                col = "cream_paper" if (dy < 8 and couloir > 0.0) else ("water_foam" if couloir > -0.2 else "river_shallow")
            cv.put(xx, yy, col)
    return cv


def make_scenery_frostpine_trees() -> Canvas:
    """Plane 2 (180x135): Far frosted valley treeline sitting between Mist Veil #1 and #2."""
    rng = random.Random(20261210)
    cv = Canvas(W, H)
    far_specs = [
        (46, 26, 7), (54, 22, 6), (61, 28, 7), (69, 24, 6), (76, 19, 6),
        (83, 25, 7), (90, 20, 6), (97, 17, 5), (104, 21, 6), (111, 24, 7),
        (118, 19, 6), (125, 25, 7), (132, 22, 6), (139, 27, 7), (146, 22, 6),
    ]
    for tx, th, hw in far_specs:
        _draw_lush_snow_spruce(cv, tx, WATER_Y + 2, th, hw, rng, depth="far")
    return cv


def make_scenery_frostpine_mid() -> Canvas:
    """Plane 3 (180x135): Midground misty spruce grove & distant snowy riverbend islet."""
    rng = random.Random(20261211)
    cv = Canvas(W, H)
    mid_left_trees = [
        (26, 80, 64, 14),
        (41, 80, 62, 14),
        (55, 79, 54, 13),
        (67, 79, 44, 11),
        (75, 79, 31, 8),
    ]
    for tx, by, th, hw in mid_left_trees:
        _draw_lush_snow_spruce(cv, tx, by, th, hw, rng, depth="mid")

    mid_right_trees = [
        (132, 80, 33, 9),
        (143, 81, 46, 12),
        (157, 82, 50, 12),
    ]
    for tx, by, th, hw in mid_right_trees:
        _draw_lush_snow_spruce(cv, tx, by, th, hw, rng, depth="mid")

    for xx in range(80, 115):
        h_bump = int(round(2.8 * math.sin((xx - 80) / 35.0 * math.pi)))
        for yy in range(77 - h_bump, 82):
            cv.put(xx, yy, "cream_paper" if yy < 79 else "oak_warm")
    return cv


def make_scenery_frostpine_hero() -> Canvas:
    """Plane 4A (180x135): Ultra-lush overlapping hero spruces & right windswept alpine pine."""
    rng = random.Random(20261212)
    cv = Canvas(W, H)

    # Dark understory shadow tucked strictly behind inner left trunks (non-boxy left edge!)
    for x in range(15, 65):
        edge_lift = max(0.0, (24 - x) * 1.4)
        top_u = int(round(52 + edge_lift + 12 * ((x - 15) / 50.0) + 2.2 * math.sin(x * 0.25)))
        for y in range(top_u, 80):
            col = "ink_plum" if (y > 66 or (x + y) % 3 == 0) else "moss_shadow"
            cv.put(x, y, col)

    hero_left = [
        (14, 80, 48, 12),
        (24, 81, 72, 16),
        (37, 80, 75, 16),
        (50, 80, 58, 14),
        (62, 79, 43, 12),
    ]
    for tx, by, th, hw in hero_left:
        _draw_lush_snow_spruce(cv, tx, by, th, hw, rng, depth="near")

    for bx, by, rx, ry in [(12, 79, 7, 4), (27, 78, 10, 4), (46, 78, 9, 4), (65, 77, 7, 3)]:
        _draw_snowy_pine_bush(cv, bx, by, rx, ry, depth="near")

    _draw_lush_snow_spruce(cv, 165, 82, 54, 12, rng, depth="near")
    _draw_lush_windswept_pine(cv, 151, 83, rng)
    for bx, by, rx, ry in [(163, 82, 8, 4), (170, 84, 5, 3), (141, 80, 6, 3)]:
        _draw_snowy_pine_bush(cv, bx, by, rx, ry, depth="near")
    return cv


def make_scenery_frostpine_fg() -> Canvas:
    """Plane 4B (180x135): Curved snowbanks, golden winter reeds, 3D boulders, cedar log seat,
    floating golden Yuzu oranges & frosted foreground reeds framing the organic floating cove!
    """
    rng = random.Random(20261213)
    cv = Canvas(W, H)

    # 1. Left curved organic snowy bank + sunlit golden reeds
    for x in range(6, 95):
        outer_taper = min(1.0, (x - 6) / 11.0)
        outer_round = math.sin(outer_taper * math.pi * 0.5)
        top_y = int(round(77.0 + 3.5 * (1.0 - outer_round) + 1.6 * math.sin(x * 0.085) + 0.7 * math.cos(x * 0.19)))
        if x < 50:
            bot_y = int(round(89.5 - 5.5 * (1.0 - outer_round) + 1.5 * math.sin(x * 0.11)))
        elif x < 74:
            u = (x - 50) / 24.0
            bot_y = int(round(90.0 - 5.5 * (u ** 1.3) + math.sin(x * 0.25)))
        else:
            u = (x - 74) / 21.0
            bot_y = int(round(84.5 - 4.5 * u))
        if bot_y <= top_y + 2:
            continue
        snow_h = max(3, int((bot_y - top_y) * 0.65))
        for y in range(top_y, bot_y + 1):
            d = y - top_y
            if d < snow_h - 2:
                col = "cream_paper" if (d <= 2 or (x + d * 3) % 7 != 0) else "water_foam"
            elif d < snow_h:
                col = "water_foam" if (x + y) % 3 != 0 else "river_shallow"
            elif d < bot_y - top_y - 1:
                col = "oak_warm" if (x % 3 == 0) else "cedar_base"
            else:
                col = "bark_dark" if x % 2 == 0 else "ink_plum"
            cv.put(x, y, col)
        if x % 2 == 0 and 10 <= x < 90:
            cv.put(x, bot_y - 1, "sand_highlight" if x % 4 == 0 else "oak_warm")
            if rng.random() < 0.65:
                cv.put(x, bot_y + 1, "bark_dark")
        if 10 <= x < 72 and rng.random() < 0.64:
            gh = rng.randint(3, 8)
            lean = rng.choice([-1, 0, 0, 1])
            for k in range(gh):
                rx = x + (lean if k > gh // 2 else 0)
                ry = top_y - k
                rc = "honey_glow" if (k == gh - 1 and rng.random() < 0.5) else ("sand_highlight" if k >= gh // 2 else "oak_warm")
                cv.put(rx, ry, rc)

    # 2. Right curved organic snowy bank + sunlit golden reeds
    for x in range(103, 174):
        nose = math.sin(min(1.0, (x - 103) / 22.0) * math.pi * 0.5)
        outer_taper = min(1.0, (173 - x) / 14.0)
        outer_round = math.sin(outer_taper * math.pi * 0.5)
        top_y = int(round(92.5 - 12.0 * nose + 3.5 * (1.0 - outer_round) + 1.3 * math.sin(x * 0.11)))
        bot_y = int(round(96.5 + 8.8 * math.sin(min(1.0, (x - 103) / 36.0) * math.pi * 0.5) - 7.5 * (1.0 - outer_round) + 1.0 * math.cos(x * 0.14)))
        if bot_y <= top_y + 2:
            continue
        snow_h = max(3, int((bot_y - top_y) * 0.68))
        for y in range(top_y, bot_y + 1):
            d = y - top_y
            if d < snow_h - 3:
                ridge = math.sin((x - 115) * 0.09 + d * 0.25)
                col = "cream_paper" if (d <= 2 or ridge > -0.25) else "water_foam"
            elif d < snow_h:
                col = "water_foam" if (x + y) % 4 != 0 else "river_shallow"
            elif d < bot_y - top_y - 1:
                col = "oak_warm" if x % 3 == 0 else "cedar_base"
            else:
                col = "bark_dark" if x % 2 == 0 else "ink_plum"
            cv.put(x, y, col)
        if x % 2 == 0 and x < 166:
            cv.put(x, bot_y - 2, "sand_highlight" if x % 4 == 0 else "oak_warm")
            if rng.random() < 0.7:
                cv.put(x, bot_y + 1, "bark_dark")
        if 134 <= x <= 167 and rng.random() < 0.72:
            gh = rng.randint(4, 10)
            lean = rng.choice([-1, 0, 1])
            for k in range(gh):
                rx = x + (lean if k > gh // 2 else 0)
                ry = top_y - k
                rc = "honey_glow" if (k >= gh - 2 and rng.random() < 0.55) else ("sand_highlight" if k >= gh // 2 else "oak_warm")
                cv.put(rx, ry, rc)

    # 3. Sculpted Cedar Log Seat for Bank-Seated Angler (at ax=119, ay=74 -> log x=122..138, y=90..96)
    ax, ay = 119, 74
    cv.rect(ax + 3, ay + 16, 16, 6, "ink_plum")
    cv.rect(ax + 4, ay + 17, 14, 4, "cedar_base")
    cv.hline(ax + 5, ay + 17, 12, "oak_warm")
    cv.hline(ax + 5, ay + 20, 12, "bark_dark")
    cv.rect(ax + 4, ay + 17, 3, 4, "sand_highlight")
    cv.put(ax + 5, ay + 18, "cedar_base")
    cv.put(ax + 5, ay + 19, "oak_warm")

    # 4. Sculpted 3D Snow-Capped Hot-Spring & Cove-Rim Boulders
    _draw_sculpted_snow_boulder(cv, 26, 96, 7, 4)
    _draw_sculpted_snow_boulder(cv, 62, 97, 6, 4)
    _draw_sculpted_snow_boulder(cv, 26, 121, 9, 5)
    _draw_sculpted_snow_boulder(cv, 15, 114, 6, 4)
    _draw_sculpted_snow_boulder(cv, 152, 121, 10, 5)
    _draw_sculpted_snow_boulder(cv, 163, 113, 6, 4)

    # 5. Floating Golden Yuzu Oranges bobbing beside Capybara's warm pocket
    for yx, yy in [(20, 105), (66, 104)]:
        cv.hline(yx - 1, yy + 3, 6, "water_foam")
        cv.rect(yx, yy, 4, 4, "ink_plum")
        cv.rect(yx + 1, yy + 1, 2, 2, "amber_gold")
        cv.put(yx + 1, yy + 1, "honey_glow")
        cv.put(yx + 2, yy - 1, "sage_leaf")

    # 6. Silhouetted Frosted Foreground Reeds breaking the outer cove curve organically!
    left_reeds = [
        ((15, 118), (11, 108), (7, 99)),
        ((20, 122), (18, 111), (15, 101)),
        ((26, 125), (27, 115), (30, 107)),
        ((33, 128), (36, 120), (40, 113)),
        ((42, 130), (45, 124), (48, 119)),
    ]
    for p0, p1, p2 in left_reeds:
        _draw_bezier_branch(cv, p0, p1, p2, 1.5, 0.85, "ink_plum", "ink_plum", "deep_slate", steps=28)
        cv.put(int(p2[0]), int(p2[1]), "water_foam")

    right_reeds = [
        ((164, 117), (168, 107), (171, 98)),
        ((159, 122), (161, 111), (163, 102)),
        ((153, 125), (151, 115), (147, 107)),
        ((145, 128), (142, 120), (138, 114)),
        ((136, 130), (133, 124), (130, 119)),
    ]
    for p0, p1, p2 in right_reeds:
        _draw_bezier_branch(cv, p0, p1, p2, 1.5, 0.85, "ink_plum", "ink_plum", "deep_slate", steps=28)
        cv.put(int(p2[0]), int(p2[1]), "water_foam")

    return cv


# =============================================================================
# D. SMART NOTCH WINTER PROPS & EXCLUSIVE BUNDLE DECOR
# =============================================================================

def make_scenery_mini_frostpine() -> Canvas:
    """16x22, 2 frames: Swaying snow-laden mini alpine spruce (WORLD emblem & Smart Notch)."""
    frames: List[Canvas] = []
    for shift in (0, 1):
        c = Canvas(16, 22)
        c.rect(7, 17, 2, 5, "bark_dark")
        c.vline(8, 17, 5, "cedar_base")
        tiers = [
            (2, 1 + shift, 1),
            (4, 3 + shift, 2),
            (6, 4 + shift, 2),
            (9, 5, 3),
            (12, 6, 3),
            (15, 7, 3),
        ]
        for ty, hw, h in tiers:
            cx = 7 + (shift if ty < 9 else 0)
            for dy in range(h):
                w = hw - (1 if dy == 0 and hw > 2 else 0)
                for dx in range(-w, w + 1):
                    px, py = cx + dx, ty + dy
                    if not (0 <= px < 16 and 0 <= py < 20):
                        continue
                    if dy == 0:
                        col = "cream_paper" if dx >= 0 else "water_foam"
                    elif dy == 1:
                        col = "pine_base" if dx > 0 else "moss_shadow"
                    else:
                        col = "river_deep" if dx >= 0 else "ink_plum"
                    c.put(px, py, col)
        c.put(7 + shift, 1, "cream_paper")
        frames.append(c)
    return assemble_strip(frames)


def make_scenery_snow_bush() -> Canvas:
    """24x16, 2 frames: Swaying snow-dusted evergreen shrub (Smart Notch)."""
    frames: List[Canvas] = []
    for shift in (0, 1):
        c = Canvas(24, 16)
        blobs = [(6 + shift, 10, 5, 4), (12, 8, 6, 5), (18 - shift, 10, 5, 4)]
        for bx, by, rx, ry in blobs:
            for dy in range(-ry, ry + 1):
                for dx in range(-rx, rx + 1):
                    if (dx / float(rx)) ** 2 + (dy / float(ry)) ** 2 <= 1.0:
                        px, py = bx + dx, by + dy
                        if not (0 <= px < 24 and 0 <= py < 16):
                            continue
                        if dy <= -ry + 1:
                            col = "cream_paper" if dx >= 0 else "water_foam"
                        elif dy <= 0:
                            col = "pine_base" if dx > 0 else "moss_shadow"
                        elif dy < ry:
                            col = "moss_shadow" if dx >= -1 else "ink_plum"
                        else:
                            col = "ink_plum"
                        c.put(px, py, col)
        frames.append(c)
    return assemble_strip(frames)


def make_prop_frost_mini_dock() -> Canvas:
    """54x16, 1 frame: Snow-dusted cedar winter dock for Smart Notch."""
    c = Canvas(54, 16)
    # Sturdy cedar pilings
    for px in (4, 18, 34, 48):
        c.rect(px, 6, 3, 10, "ink_plum")
        c.vline(px + 1, 6, 10, "bark_dark")
        c.put(px + 1, 14, "river_deep")
    # Cedar deck planks
    c.rect(1, 3, 52, 5, "ink_plum")
    c.rect(2, 4, 50, 3, "cedar_base")
    c.hline(2, 4, 50, "oak_warm")
    for px in range(6, 50, 6):
        c.vline(px, 4, 3, "bark_dark")
    # Crisp pillowy snow drift blanketing the top of the dock planks!
    for x in range(2, 52):
        h = 2 if (x % 7 != 0 and x % 11 != 0) else 1
        for dy in range(h):
            c.put(x, 2 + dy, "cream_paper" if dy == 0 else "water_foam")
    # Tiny glowing winter lantern post on left corner
    c.rect(4, 0, 3, 3, "ink_plum")
    c.put(5, 1, "honey_glow")
    return c


def make_decor_yuzu_tub() -> Canvas:
    """16x16, 2 frames: Cozy wooden cedar tub filled with steaming golden Yuzu oranges (Frostpine Bundle reward!)."""
    f0 = [
        "................",
        "......W...W.....",
        ".....W.....W....",
        "................",
        "....GG..GG......",
        "...KAAKKAAK.....",
        "..KAHAAKAHAK....",
        "..KKAAKKAAKK....",
        ".KCCCCCCCCCCK...",
        ".KOOOOCCOOOOK...",
        ".KBBBBBBBBBBK...",
        ".KCCCCOOCCCCK...",
        "..KCCCCCCCCK....",
        "..KBBBBBBBBK....",
        "...KKKKKKKK.....",
        "................",
    ]
    f1 = [
        ".....W.....W....",
        "......W...W.....",
        ".......W.W......",
        "................",
        "....GG..GG......",
        "...KAAKKAAK.....",
        "..KAHAAKAHAK....",
        "..KKAAKKAAKK....",
        ".KCCCCCCCCCCK...",
        ".KOOOOCCOOOOK...",
        ".KBBBBBBBBBBK...",
        ".KCCCCOOCCCCK...",
        "..KCCCCCCCCK....",
        "..KBBBBBBBBK....",
        "...KKKKKKKK.....",
        "................",
    ]
    frames = []
    for g in (f0, f1):
        c = Canvas(16, 16)
        c.blit_grid(g)
        frames.append(c)
    return assemble_strip(frames)
