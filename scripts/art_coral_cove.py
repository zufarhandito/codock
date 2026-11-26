"""Hand-crafted modular pixel art for Biome 3: Coral Cove (Teluk Karang).

Includes:
- 8 native Coral Cove marine species (16x16, 1 frame each)
- 8 modular reusable tropical coastal & reef scenery/prop assets:
  * scenery_coral_islet (180x44, 1f)  — Distant misty tropical atoll islet
  * scenery_coral_bg (180x90, 1f)     — Organic coastal cove base & tidepool silhouette
  * scenery_palm_tree (48x44, 2f)     — Leaning swaying coconut palm (diorama & promenade)
  * scenery_mini_palm (16x22, 2f)     — Compact swaying mini palm (WORLD emblem & Smart Notch)
  * scenery_coral_bush (24x16, 2f)    — Blooming coastal hibiscus shrub (diorama & Smart Notch)
  * scenery_coral_cluster (20x16, 1f) — Tidepool coral-encrusted rock (Smart Notch & Promenade)
  * prop_beach_lantern (16x22, 3f)    — Driftwood post seaside glass lantern (diorama & Notch)
  * prop_coral_mini_dock (54x16, 1f)  — Coastal sandstone & driftwood promenade deck

Strict Cozy Riverbank 24 palette & hard binary alpha (0 or 255).
"""

from __future__ import annotations
import math
from typing import List
from palette import Canvas, assemble_strip


# =============================================================================
# A. 8 NATIVE CORAL COVE MARINE SPECIES (16x16 px, 1 frame each, facing LEFT)
# =============================================================================

def make_fish_clownfish() -> Canvas:
    """Common: Bright coral-orange Clownfish with crisp cream vertical stripes."""
    grid = [
        "................",
        "................",
        ".....KKKKK......",
        "....KffPPfK.....",
        "...KffKPPffK..KK",
        "..KffKPffPPfKKfK",
        ".KfKffPffPPffKfK",
        ".KffffPffPPffKfK",
        ".KffTTKffPPTTKfK",
        "..KKTTKTTPPKKfKK",
        "....KKKKKKK..KK.",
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
    c.put(6, 6, "cream_paper")
    c.put(10, 6, "cream_paper")
    c.put(14, 6, "amber_gold")
    return c


def make_fish_blue_tang() -> Canvas:
    """Common: Royal-blue Reef Blue Tang with dark slate marking & golden tail."""
    grid = [
        "................",
        "................",
        ".....KKKKKK.....",
        "....KwwwwwDK....",
        "...KwwwSSwDDK.KK",
        "..KwwKwwSSwDDKAK",
        ".KwwKwwwSSwDDKAK",
        ".KwwwwwwDDDDrKHK",
        ".KrrwwwwDDrrrKAK",
        "..KKrrrrrrrrK.KK",
        "....KKKKKKKK....",
        ".....KrrK.......",
        "......KK........",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(3, 6, "ink_plum")
    c.put(4, 5, "water_foam")
    c.put(8, 5, "deep_slate")
    c.put(9, 5, "deep_slate")
    c.put(14, 6, "amber_gold")
    c.put(14, 7, "honey_glow")
    return c


def make_fish_reef_crab() -> Canvas:
    """Common: Lively bright Reef Crab with raised coral pincers & cream eye stalks."""
    grid = [
        "................",
        "................",
        "..KK........KK..",
        ".KffK..KK..KffK.",
        ".KfAK.KPKPKKAfK.",
        "..KffKffffKffK..",
        "...KKffffffKK...",
        "..KTTffAAffTTK..",
        ".KTTffTTTTffTTK.",
        "..K.KTTTTTTK.K..",
        ".K..KTTTTTTK..K.",
        "K..K.KKKKKK.K..K",
        "...K........K...",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(6, 3, "ink_plum")
    c.put(9, 3, "ink_plum")
    c.put(6, 4, "cream_paper")
    c.put(9, 4, "cream_paper")
    c.put(7, 6, "honey_glow")
    c.put(8, 6, "amber_gold")
    return c


def make_fish_butterflyfish() -> Canvas:
    """Uncommon: Sunlit Golden Butterflyfish with dark eye stripe & pointed snout."""
    grid = [
        "................",
        "......KKKK......",
        ".....KHHHHK.....",
        "....KHHAAAHK....",
        "...KHKAAAAAHK...",
        "..KHKAAHHAAAK.KK",
        ".KPKKAAHHAAAKKHK",
        "KPPKAAAHHAAAKKAK",
        ".KPKKAAHHAAAKKHK",
        "..KHKAAAAAffK.KK",
        "...KKAAffAAK....",
        "....KKAffAK.....",
        ".....KKKKK......",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(3, 6, "ink_plum")
    c.put(4, 5, "ink_plum")
    c.put(4, 6, "ink_plum")
    c.put(4, 7, "ink_plum")
    c.put(4, 8, "ink_plum")
    c.put(7, 5, "honey_glow")
    c.put(10, 6, "soft_berry")
    return c


def make_fish_reef_squid() -> Canvas:
    """Uncommon: Graceful Reef Squid with rose-speckled mantle & trailing arms."""
    grid = [
        "................",
        ".....KKKK.......",
        "....KEPPPK......",
        "...KPPFFEPK.....",
        "..KEPPFFPPPK....",
        "...KKPFFPPPK....",
        "....KFFPPFFK....",
        ".....KFKFFK.....",
        "......KFFPKK....",
        "......KPFFKPK...",
        ".......KPK.KPK..",
        "........KK..KK..",
        ".........K..K...",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(7, 7, "ink_plum")
    c.put(9, 7, "ink_plum")
    c.put(5, 3, "cream_paper")
    c.put(6, 4, "soft_berry")
    c.put(8, 5, "coral_fish")
    c.put(10, 9, "peach_skin")
    c.put(12, 10, "soft_berry")
    return c


def make_fish_seahorse() -> Canvas:
    """Rare: Golden Coral Seahorse with proud crown & curled tail."""
    grid = [
        "................",
        "......KKKK......",
        ".....KAHHAK.....",
        "....KAAHHAAK....",
        "..KKKAKHAAAK....",
        "..KPPKAAAAAKK...",
        "....KKAAffAKHK..",
        ".....KAAffAKAK..",
        ".....KAAffAKK...",
        "......KAAffK....",
        ".......KAAAK....",
        "......KAAKAK....",
        ".....KAAKKK.....",
        "......KKK.......",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(6, 4, "ink_plum")
    c.put(7, 3, "honey_glow")
    c.put(11, 6, "water_foam")
    c.put(11, 7, "honey_glow")
    c.put(8, 8, "coral_fish")
    return c


def make_fish_lionfish() -> Canvas:
    """Rare: Dramatic Reef Lionfish with radiating crimson & cream venomous plumes."""
    grid = [
        ".....K..K..K....",
        "....KEK.KPKKEK..",
        "...K.KEKPKPK.K..",
        "..KPKKEPPPEKKPK.",
        ".K.KPEPPfPPPEK..",
        "..KPKfPPfPPfKKP.",
        ".KEKffPPfPPffKPK",
        "..KPEfPPfPPfKKP.",
        "...KKEPPfPPPEK..",
        "....K.KEPKPK.K..",
        ".....K.KEPK.K...",
        "......K..K......",
        "................",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(4, 6, "ink_plum")
    c.put(5, 5, "honey_glow")
    c.put(8, 6, "soft_berry")
    c.put(11, 6, "terracotta")
    return c


def make_fish_pearl_manta() -> Canvas:
    """Mythic: Legendary Pearl Manta Ray gliding with luminous honey-pearl wing spots."""
    grid = [
        "................",
        ".......KK.......",
        "......KwwK......",
        ".....KwwWWK.....",
        "....KwwHWWwK....",
        "...KrrwWWwrrK...",
        "..KDrwHWWwrrDK..",
        ".KDrrwWWWWwrrDK.",
        "..KKDrwWWwrDKK..",
        "....KKDrrDKK....",
        "......KDDK......",
        ".......KDK......",
        "........KDK.....",
        ".........KWK....",
        "..........KK....",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(5, 6, "ink_plum")
    c.put(10, 6, "ink_plum")
    c.put(6, 4, "honey_glow")
    c.put(9, 4, "honey_glow")
    c.put(5, 7, "honey_glow")
    c.put(10, 7, "honey_glow")
    c.put(7, 6, "cream_paper")
    c.put(8, 6, "cream_paper")
    return c


# =============================================================================
# B. 8 MODULAR REUSABLE COASTAL & REEF SCENERY / NOTCH / PROMENADE ASSETS
# =============================================================================

def make_scenery_coral_islet() -> Canvas:
    """180x44 far tropical atoll islet silhouette with tiny leaning palm (drawn at y=14)."""
    c = Canvas(180, 44)
    # Drawn cleanly in upper-left/mid horizon (y=20..30 inside this 44px strip -> diorama y=34..44)
    for x in range(28, 98):
        h1 = 8.2 * math.exp(-((x - 58.0) / 14.0) ** 2)
        h2 = 4.2 * math.exp(-((x - 76.0) / 9.0) ** 2)
        h3 = 3.0 * math.exp(-((x - 38.0) / 5.5) ** 2)
        top_y = int(round(29.5 - max(h1, h2, h3)))
        if top_y >= 29:
            continue
        for y in range(top_y, 31):
            if y == top_y:
                col = "water_foam"
            elif y < top_y + 3:
                col = "river_shallow"
            else:
                col = "river_mid"
            c.put(x, y, col)

    # Tiny distant palm silhouette perched atop the atoll crown
    for dy in range(4):
        c.put(59 + (1 if dy < 2 else 0), 21 - dy, "river_mid")
    for lx, ly in [(57, 18), (58, 17), (61, 17), (62, 18)]:
        c.put(lx, ly, "river_shallow")
    return c


def make_scenery_coral_bg() -> Canvas:
    """180x90 organic ocean cove silhouette mask & sunlit coastal bedrock foundation."""
    c = Canvas(180, 90)
    # Tapered organic ocean lagoon mask (y=43..86) matching Coral Cove V3 exactly
    for y in range(43, 87):
        t = (y - 43.0) / 44.0
        left_x = int(round(15.0 - 9.0 * math.sin(t * math.pi * 0.55) + 0.8 * math.sin(y * 0.3)))
        right_x = int(round(163.0 + 9.0 * math.sin(t * math.pi * 0.55) + 0.8 * math.cos(y * 0.28)))
        for x in range(max(3, left_x), min(177, right_x + 1)):
            if y < 53:
                col = "river_shallow"
            elif y < 68:
                col = "river_mid"
            else:
                col = "river_deep"
            c.put(x, y, col)

    # Above-water sunlit left tidepool rock foundation (Si Kodock's perch)
    c.ellipse(14, 43, 9, 4, "sand_highlight")
    c.ellipse(9, 45, 5, 3, "oak_warm")
    # Above-water sunlit right coastal cliff foundation (Angler's perch)
    c.ellipse(126, 44, 13, 5, "sand_highlight")
    c.ellipse(145, 42, 18, 6, "parchment_mid")
    c.ellipse(161, 44, 13, 6, "sand_highlight")
    return c


def make_scenery_palm_tree() -> Canvas:
    """48x44 (2 frames) reusable gracefully leaning tropical coconut palm tree."""
    frames: List[Canvas] = []
    for f in range(2):
        c = Canvas(48, 44)
        sway = 1 if f == 1 else 0

        # Curved segmented palm trunk rising from bottom-right (34, 41) up to crown (23 + sway, 12)
        for i in range(29):
            frac = i / 28.0
            sy = 41 - i
            sx = int(round(34.0 - 11.0 * (frac ** 1.15) - 2.0 * math.sin(frac * math.pi) + sway * frac))
            w_half = 2 if i < 10 else 1
            is_ring = (i % 4 == 0)
            c.put(sx - w_half - 1, sy, "ink_plum")
            c.put(sx + w_half + 1, sy, "ink_plum")
            for dx in range(-w_half, w_half + 1):
                if is_ring:
                    col = "bark_dark" if dx >= 0 else "cedar_base"
                else:
                    col = "sand_highlight" if dx == -w_half else ("oak_warm" if dx <= 0 else "cedar_base")
                c.put(sx + dx, sy, col)

        cx_crown = 23 + sway
        cy_crown = 12
        # Coconuts tucked right under the fronds
        for dx, dy in [(-1, 2), (1, 2), (0, 3)]:
            c.put(cx_crown + dx, cy_crown + dy, "bark_dark")
            c.put(cx_crown + dx, cy_crown + dy - 1, "cedar_base")

        # 6 lush arched palm fronds with swaying tips
        fronds = [
            (-1, 22, 5.5, 9.0),
            (-1, 17, 8.5, 3.0),
            (-1, 14, 2.0, 10.5),
            (1, 19, 5.0, 9.5),
            (1, 15, 8.0, 3.5),
            (1, 12, 1.5, 10.5),
        ]
        for d, length, up, droop in fronds:
            for step in range(1, length + 1):
                t = step / length
                fx = cx_crown + d * step
                fy = int(round(cy_crown - up * math.sin(t * math.pi * 0.78) + droop * (t ** 1.9) + (sway if t > 0.65 else 0)))
                if not (0 <= fx < 48 and 1 <= fy < 43):
                    continue
                spine_c = "sprout_tip" if t < 0.55 else "sage_leaf"
                c.put(fx, fy - 1, "ink_plum")
                c.put(fx, fy, spine_c)
                if step >= 3 and step % 2 == 1:
                    leaf_len = 2 + int(2.6 * math.sin(t * math.pi))
                    for ldy in range(1, leaf_len + 1):
                        lc = "sage_leaf" if ldy == 1 else ("pine_base" if ldy == 2 else "moss_shadow")
                        c.put(fx, fy + ldy, lc)
                    if fy + leaf_len + 1 < 43:
                        c.put(fx, fy + leaf_len + 1, "ink_plum")
        frames.append(c)
    return assemble_strip(frames)


def make_scenery_mini_palm() -> Canvas:
    """16x22 (2 frames) reusable compact swaying palm tree for WORLD emblem & Smart Notch."""
    frames: List[Canvas] = []
    for f in range(2):
        c = Canvas(16, 22)
        sw = 1 if f == 1 else 0
        # Curved little trunk
        trunk = [(9, 20), (9, 19), (8, 18), (8, 17), (8, 16), (7, 15), (7, 14), (7, 13), (7, 12), (8, 11), (8, 10)]
        for idx, (tx, ty) in enumerate(trunk):
            ox = sw if idx >= 7 else 0
            c.put(tx + ox - 1, ty, "ink_plum")
            c.put(tx + ox, ty, "oak_warm" if idx % 2 == 0 else "cedar_base")
            c.put(tx + ox + 1, ty, "sand_highlight" if idx < 5 else "cedar_base")
            c.put(tx + ox + 2, ty, "ink_plum")

        # Coconuts
        cx, cy = 8 + sw, 9
        c.put(cx - 1, cy + 1, "bark_dark")
        c.put(cx + 1, cy + 1, "bark_dark")

        # 5 lush little fronds
        frond_pts = [
            # Left upper
            (cx - 1, cy - 1, "sprout_tip"), (cx - 2, cy - 2, "sprout_tip"), (cx - 4, cy - 2, "sage_leaf"), (cx - 5, cy - 1, "pine_base"),
            # Left lower
            (cx - 2, cy, "sage_leaf"), (cx - 4, cy + 1, "sage_leaf"), (cx - 6, cy + 2, "pine_base"), (cx - 7, cy + 4, "moss_shadow"),
            # Center top
            (cx, cy - 2, "sprout_tip"), (cx + 1, cy - 3, "sprout_tip"), (cx + 2, cy - 3, "sage_leaf"),
            # Right upper
            (cx + 1, cy - 1, "sprout_tip"), (cx + 3, cy - 2, "sage_leaf"), (cx + 5, cy - 1, "pine_base"),
            # Right lower
            (cx + 2, cy, "sage_leaf"), (cx + 4, cy + 1, "sage_leaf"), (cx + 5, cy + 3, "pine_base"), (cx + 6, cy + 4, "moss_shadow"),
        ]
        for px, py, col in frond_pts:
            c.put(px, py, col)
            c.put(px, py + 1, "pine_base" if col == "sprout_tip" else "moss_shadow")
        c.outline("ink_plum")
        # Crisp bright leaf highlights
        c.put(cx - 2, cy - 2, "sprout_tip")
        c.put(cx, cy - 2, "sprout_tip")
        c.put(cx + 2, cy - 1, "sprout_tip")
        frames.append(c)
    return assemble_strip(frames)


def make_scenery_coral_bush() -> Canvas:
    """24x16 (2 frames) reusable tropical seaside bush with hibiscus coral & honey flowers."""
    frames: List[Canvas] = []
    for f in range(2):
        c = Canvas(24, 16)
        dx = 1 if f == 1 else 0
        c.ellipse(7, 10, 6, 4, "moss_shadow")
        c.ellipse(16, 10, 6, 4, "moss_shadow")
        c.ellipse(12, 8, 7, 5, "pine_base")
        c.ellipse(8 + dx, 8, 5, 3, "sage_leaf")
        c.ellipse(15 + dx, 8, 5, 3, "sage_leaf")
        c.ellipse(12 + dx, 6, 4, 2, "sprout_tip")
        c.outline("ink_plum")
        # Bright tropical hibiscus blooms
        for bx, by, col in [
            (7 + dx, 7, "coral_fish"),
            (8 + dx, 7, "honey_glow"),
            (13 + dx, 5, "soft_berry"),
            (14 + dx, 5, "cream_paper"),
            (17 + dx, 9, "amber_gold"),
            (11, 11, "coral_fish"),
        ]:
            c.put(bx, by, col)
        frames.append(c)
    return assemble_strip(frames)


def make_scenery_coral_cluster() -> Canvas:
    """20x16 (1f) reusable coastal limestone boulder crowned with colorful coral & sea grass."""
    c = Canvas(20, 16)
    c.ellipse(10, 11, 8, 4, "oak_warm")
    c.ellipse(9, 10, 6, 3, "sand_highlight")
    c.ellipse(13, 12, 5, 3, "cedar_base")
    # Coral branches sprouting from the tidepool stone
    for px, py, col in [
        (5, 7, "coral_fish"), (5, 6, "coral_fish"), (4, 5, "honey_glow"), (6, 5, "coral_fish"),
        (10, 6, "soft_berry"), (10, 5, "soft_berry"), (9, 4, "cream_paper"), (11, 4, "soft_berry"),
        (14, 7, "river_shallow"), (15, 6, "water_foam"), (13, 6, "river_shallow"),
        (7, 8, "sage_leaf"), (7, 7, "sprout_tip"),
    ]:
        c.put(px, py, col)
    c.outline("ink_plum")
    c.put(4, 5, "honey_glow")
    c.put(9, 4, "cream_paper")
    c.put(15, 6, "water_foam")
    return c


def make_prop_beach_lantern() -> Canvas:
    """16x22 (3 frames: off, glow A, glow B) cozy seaside driftwood post glass lantern."""
    frames: List[Canvas] = []
    for f in range(3):
        c = Canvas(16, 22)
        # Weathered driftwood upright post on right (x=10..12, y=6..20)
        for y in range(6, 21):
            c.put(10, y, "ink_plum")
            c.put(11, y, "oak_warm" if y % 3 == 0 else "cedar_base")
            c.put(12, y, "bark_dark")
            c.put(13, y, "ink_plum")
        # Driftwood base pebbles
        c.hline(8, 20, 7, "sand_highlight")
        c.hline(7, 21, 9, "ink_plum")

        # Horizontal driftwood hanging arm (x=4..12, y=5..6)
        c.hline(4, 5, 9, "ink_plum")
        c.hline(5, 6, 7, "cedar_base")
        c.put(6, 6, "oak_warm")
        c.hline(5, 7, 6, "ink_plum")

        # Hanging nautical rope & brass glass lantern (x=4..8, y=8..15)
        c.put(6, 7, "sand_highlight")
        c.hline(4, 8, 5, "ink_plum")
        c.hline(5, 9, 3, "deep_slate")
        c.hline(5, 14, 3, "deep_slate")
        c.hline(4, 15, 5, "ink_plum")
        for y in range(9, 15):
            c.put(4, y, "ink_plum")
            c.put(8, y, "ink_plum")

        # Glass chamber interior (x=5..7, y=10..13)
        if f == 0:
            for y in range(10, 14):
                for x in range(5, 8):
                    c.put(x, y, "water_foam" if x == 5 else "river_shallow")
            c.put(6, 12, "cream_paper")
        else:
            for y in range(10, 14):
                for x in range(5, 8):
                    if (f == 1 and y in (11, 12) and x == 6) or (f == 2 and y == 11 and x in (5, 6)):
                        c.put(x, y, "cream_paper")
                    elif y in (10, 11, 12):
                        c.put(x, y, "honey_glow")
                    else:
                        c.put(x, y, "amber_gold")
        frames.append(c)
    return assemble_strip(frames)


def make_prop_coral_mini_dock() -> Canvas:
    """54x16 (1f) coastal sunlit coral-sandstone ledge & driftwood perch for Bottom Promenade."""
    c = Canvas(54, 16)
    # Organic rounded sunlit coral-sand promontory + weathered beach driftwood planks
    for x in range(4, 50):
        edge = 2 if (x < 9 or x > 44) else 0
        top_y = 3 + edge + (1 if (x * 5) % 13 == 0 else 0)
        for y in range(top_y, 15):
            if y == top_y:
                col = "cream_paper" if x % 3 == 0 else "parchment_mid"
            elif y < top_y + 3:
                col = "sand_highlight"
            elif y < top_y + 6:
                col = "oak_warm"
            else:
                col = "cedar_base" if (x + y) % 4 != 0 else "bark_dark"
            c.put(x, y, col)
    # Little coral accents tucked along the lower sandy base
    for px, py, col in [
        (6, 13, "coral_fish"), (7, 12, "coral_fish"), (8, 13, "amber_gold"),
        (45, 13, "soft_berry"), (46, 12, "soft_berry"), (47, 13, "coral_fish"),
        (24, 13, "river_shallow"), (25, 13, "water_foam"),
    ]:
        c.put(px, py, col)
    c.outline("ink_plum")
    # Crisp bottom trim
    c.hline(3, 15, 48, "ink_plum")
    return c
