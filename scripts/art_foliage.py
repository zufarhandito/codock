"""Modular, reusable animated foliage, rocks & sky sprites for Codock.

All sprites strictly use the Cozy Riverbank 24 palette and binary alpha (0 or 255).
Designed to be placed and reused across multiple positions/biomes with gentle sway.
"""

from __future__ import annotations
from typing import List
from palette import Canvas, assemble_strip


# =============================================================================
# 1. COZY LUSH TREE (32x40 px, 4 frames -> 128x40 px)
# Reusable riverbank tree with gnarled bark trunk & fluffy layered foliage canopy.
# 4-frame gentle breeze sway (top canopy shifts +1 / 0 / -1 / 0 px with rustling tips).
# =============================================================================

def make_scenery_tree_cozy() -> Canvas:
    """4 frames (128x40 px): Cozy riverbank tree with gently swaying leafy canopy."""
    frames: List[Canvas] = []
    # Smooth horizontal breeze wave for canopy layers: (upper_dx, mid_dx, tip_shift)
    sway_pattern = [
        (0, 0, 0),
        (1, 0, 1),
        (1, 1, 0),
        (0, 0, -1),
    ]

    for upper_dx, mid_dx, tip_shift in sway_pattern:
        c = Canvas(32, 40)

        # 1. Sturdy rustic trunk & roots (anchored around x=13..18, y=24..38)
        for y in range(23, 38):
            # Gentle organic lean and root flare at bottom
            flare = max(0, (y - 33) // 2)
            x0 = 13 - flare
            x1 = 18 + flare
            for x in range(x0, x1 + 1):
                if x == x0:
                    col = "oak_warm" if y < 34 else "cedar_base"
                elif x <= x0 + 2:
                    col = "cedar_base"
                else:
                    col = "bark_dark"
                c.put(x, y, col)
        # Small sturdy left & right branches peeking into canopy
        c.line(13, 25, 9, 21, "cedar_base")
        c.line(13, 26, 10, 22, "bark_dark")
        c.line(18, 24, 22, 20, "bark_dark")
        c.put(14, 27, "oak_warm")
        c.put(14, 31, "oak_warm")
        # Ground root tuck (moss accents around roots)
        c.hline(10, 37, 4, "moss_shadow")
        c.hline(18, 37, 4, "moss_shadow")
        c.put(11, 36, "pine_base")
        c.put(20, 36, "pine_base")

        # 2. Extra-lush multi-cluster leafy canopy (rich layered crowns & drooping boughs)
        # Deep underside foliage lobes (mid_dx)
        c.ellipse(9 + mid_dx, 21, 7.2, 5.2, "moss_shadow")
        c.ellipse(23 + mid_dx, 20, 6.8, 5.2, "moss_shadow")
        c.ellipse(16 + mid_dx, 22, 8.2, 4.8, "moss_shadow")
        c.ellipse(6 + mid_dx, 18, 4.8, 4.0, "moss_shadow")
        c.ellipse(26 + mid_dx, 17, 4.6, 3.8, "moss_shadow")

        # Mid lush foliage body (pine_base)
        c.ellipse(8 + mid_dx, 18, 6.8, 5.0, "pine_base")
        c.ellipse(23 + mid_dx, 17, 6.6, 5.0, "pine_base")
        c.ellipse(16 + upper_dx, 14, 9.0, 6.8, "pine_base")
        c.ellipse(10 + upper_dx, 11, 6.6, 5.2, "pine_base")
        c.ellipse(21 + upper_dx, 11, 6.4, 5.0, "pine_base")
        c.ellipse(15 + upper_dx, 7, 6.0, 4.4, "pine_base")

        # Sunlit top-left foliage clusters (sage_leaf)
        c.ellipse(8 + mid_dx, 16, 4.6, 3.2, "sage_leaf")
        c.ellipse(14 + upper_dx, 12, 6.2, 4.2, "sage_leaf")
        c.ellipse(21 + upper_dx, 14, 4.4, 3.0, "sage_leaf")
        c.ellipse(14 + upper_dx, 6, 4.8, 3.2, "sage_leaf")
        c.ellipse(20 + upper_dx, 9, 3.6, 2.4, "sage_leaf")

        # Crisp sprout highlights along upper-left sunlit crown
        c.ellipse(13 + upper_dx, 5, 3.0, 1.9, "sprout_tip")
        c.ellipse(7 + mid_dx, 14, 2.5, 1.6, "sprout_tip")
        c.ellipse(19 + upper_dx, 9, 2.4, 1.5, "sprout_tip")
        c.ellipse(12 + upper_dx, 11, 2.2, 1.3, "sprout_tip")

        # Painterly leaf cluster shadow pockets for rich depth
        for lx, ly in [
            (11, 20), (12, 20), (18, 18), (19, 19), (24, 20), (7, 21),
            (15, 15), (16, 15), (21, 16), (9, 13), (17, 10),
        ]:
            c.put(lx + mid_dx, ly, "moss_shadow")

        # Drooping lush outer leaf sprigs
        c.put(2 + mid_dx, 18 + (1 if tip_shift > 0 else 0), "sage_leaf")
        c.put(3 + mid_dx, 21, "pine_base")
        c.put(29 + upper_dx, 16 + (1 if tip_shift < 0 else 0), "pine_base")
        c.put(28 + mid_dx, 20, "moss_shadow")
        c.put(15 + upper_dx + (1 if tip_shift > 0 else 0), 2, "sprout_tip")
        c.put(22 + upper_dx, 7 + (1 if tip_shift > 0 else 0), "sage_leaf")

        # Tiny cozy wildflower/berry buds nestled in canopy
        c.put(9 + mid_dx, 17, "cream_paper")
        c.put(22 + upper_dx, 13, "honey_glow")
        c.put(16 + upper_dx, 11, "soft_berry")
        c.put(12 + upper_dx, 8, "cream_paper")

        c.outline("ink_plum")
        frames.append(c)

    return assemble_strip(frames)


# =============================================================================
# 1B. LUSH LAYERED RIVERSIDE PINE (28x44 px, 4 frames -> 112x44 px)
# Distinct tall conifer silhouette with tiered needle boughs that sway softly.
# Pairs with scenery_tree_cozy to create dense, varied forest edges!
# =============================================================================

def make_scenery_tree_pine() -> Canvas:
    """4 frames (112x44 px): Reusable tall layered evergreen pine with gentle breeze sway."""
    frames: List[Canvas] = []
    # (tip_dx, upper_dx, mid_dx)
    sway = [(0, 0, 0), (1, 1, 0), (1, 0, 0), (-1, 0, 0)]

    for tip_dx, upper_dx, mid_dx in sway:
        c = Canvas(28, 44)

        # Sturdy dark bark trunk at bottom (x=12..15, y=33..42)
        for y in range(32, 42):
            c.put(12, y, "cedar_base")
            c.put(13, y, "cedar_base" if y < 38 else "bark_dark")
            c.put(14, y, "bark_dark")
            c.put(15, y, "bark_dark")
        c.put(11, 41, "moss_shadow")
        c.put(16, 41, "moss_shadow")

        # 5 layered irregular conifer bough tiers (bottom widest -> crisp tip at top)
        tiers = [
            # (y_top, y_bot, half_w_top, half_w_bot, dx)
            (28, 36, 5.5, 11.2, 0),
            (21, 29, 4.2, 9.8, mid_dx),
            (15, 22, 3.2, 8.2, mid_dx),
            (9,  16, 2.0, 6.4, upper_dx),
            (3,  10, 0.5, 4.4, tip_dx),
        ]

        for tier_idx, (yt, yb, wt, wb, dx) in enumerate(tiers):
            cx = 13.5 + dx
            h = max(1, yb - yt)
            for y in range(yt, yb + 1):
                frac = (y - yt) / h
                hw = wt + (wb - wt) * frac
                x0 = int(round(cx - hw))
                x1 = int(round(cx + hw))
                for x in range(x0, x1 + 1):
                    # Scalloped bottom fringe for organic pine needle clusters
                    if y == yb and ((x - x0) % 3 == 1):
                        continue
                    rel_x = (x - cx) / max(1.0, hw)
                    if y >= yb - 1:
                        col = "moss_shadow"
                    elif rel_x < -0.25:
                        col = "sprout_tip" if (frac < 0.35 and tier_idx >= 2) else (
                            "sage_leaf" if frac < 0.72 else "pine_base"
                        )
                    elif rel_x < 0.32:
                        col = "sage_leaf" if (frac < 0.40 and tier_idx >= 1) else "pine_base"
                    else:
                        col = "pine_base" if frac < 0.50 else "moss_shadow"
                    c.put(x, y, col)

        # Crisp top needle spire pixel
        c.put(13 + tip_dx, 2, "sprout_tip")
        c.put(14 + tip_dx, 3, "sage_leaf")

        c.outline("ink_plum")
        frames.append(c)

    return assemble_strip(frames)


# =============================================================================
# 2. LUSH MOSSY BUSH (24x16 px, 2 frames -> 48x16 px)
# Reusable rounded riverbank shrub with wildflower/berry specks and 2f rustle.
# =============================================================================

def make_scenery_bush_lush() -> Canvas:
    """2 frames (48x16 px): Cozy rounded leafy bush with subtle breeze rustle."""
    frames: List[Canvas] = []
    for f in range(2):
        c = Canvas(24, 16)
        dx = 1 if f == 1 else 0

        # Shadow base
        c.ellipse(7, 11, 5.2, 3.4, "moss_shadow")
        c.ellipse(16, 11, 5.4, 3.4, "moss_shadow")
        c.ellipse(12, 11, 6.2, 3.6, "moss_shadow")

        # Mid foliage puffs
        c.ellipse(6, 9, 4.6, 3.2, "pine_base")
        c.ellipse(17, 9, 4.8, 3.2, "pine_base")
        c.ellipse(11 + dx, 7, 5.6, 3.8, "pine_base")

        # Sunlit top lobes
        c.ellipse(6, 8, 3.0, 2.0, "sage_leaf")
        c.ellipse(11 + dx, 6, 4.0, 2.4, "sage_leaf")
        c.ellipse(16 + dx, 8, 2.8, 1.8, "sage_leaf")

        # Sprout highlight dots
        c.hline(9 + dx, 4, 3, "sprout_tip")
        c.put(5, 6, "sprout_tip")
        c.put(15 + dx, 6, "sprout_tip")

        # Tiny cozy wildflower & berry pops
        c.put(8, 8, "cream_paper")
        c.put(14 + dx, 7, "soft_berry")
        c.put(18, 9, "honey_glow")

        # Leafy edge tufts
        c.put(2, 10 - f, "pine_base")
        c.put(21, 9 + f, "moss_shadow")

        c.outline("ink_plum")
        frames.append(c)

    return assemble_strip(frames)


# =============================================================================
# 3. SWAYING BAMBOO CLUMP (24x44 px, 4 frames -> 96x44 px)
# Reusable slender segmented bamboo stalks swaying gracefully in 4 frames.
# =============================================================================

def _draw_swaying_bamboo_stalk(
    c: Canvas,
    base_x: int,
    y_bot: int,
    y_top: int,
    sway_top: int,
    width: int = 2,
    natural_lean: int = -1,
) -> None:
    """Draw a segmented bamboo stalk whose upper half bends gently with wind."""
    total_h = max(1, y_bot - y_top)
    for idx, y in enumerate(range(y_bot, y_top - 1, -1)):
        frac = idx / total_h  # 0 at base, 1 at top
        # Smooth quadratic wind bend + natural slight lean
        bend = int(round((frac * frac) * (sway_top + natural_lean * 2.0)))
        cur_x = base_x + bend
        is_node = (idx % 7 == 0)
        for dx in range(width):
            if is_node:
                col = "sprout_tip" if dx == 0 else "moss_shadow"
            else:
                col = "sage_leaf" if dx == 0 else "pine_base"
            c.put(cur_x + dx, y, col)
        # Slender bamboo leaf sprays near upper nodes
        if is_node and y < y_bot - 10:
            side = -1 if ((idx // 7) % 2 == 0) else 1
            lx = cur_x + (width if side > 0 else -1)
            c.put(lx, y, "sage_leaf")
            c.put(lx + side, y - 1, "sprout_tip")
            c.put(lx + 2 * side, y - 1, "sage_leaf")
            c.put(lx + 3 * side, y + (1 if sway_top > 0 else 0), "pine_base")
            c.put(lx + side, y + 1, "pine_base")
            c.put(lx + 2 * side, y + 2, "moss_shadow")


def make_scenery_bamboo() -> Canvas:
    """4 frames (96x44 px): Reusable 3-stalk swaying bamboo clump."""
    frames: List[Canvas] = []
    sway_vals = [0, 1, 2, 1]
    for sw in sway_vals:
        c = Canvas(24, 44)
        # Back shorter stalk
        _draw_swaying_bamboo_stalk(c, 16, 42, 14, sway_top=sw, width=2, natural_lean=-1)
        # Tall main center stalk
        _draw_swaying_bamboo_stalk(c, 10, 42, 5, sway_top=sw, width=2, natural_lean=-1)
        # Slender front-left stalk
        _draw_swaying_bamboo_stalk(c, 6, 42, 17, sway_top=max(0, sw - 1), width=1, natural_lean=-1)
        c.outline("ink_plum")
        frames.append(c)
    return assemble_strip(frames)


# =============================================================================
# 4. SWAYING RIVER REEDS & CATTAILS (16x24 px, 4 frames -> 64x24 px)
# Reusable shoreline reeds with warm cattail heads, gently waving in breeze.
# =============================================================================

def _draw_swaying_reed(
    c: Canvas,
    base_x: int,
    y_bot: int,
    height: int,
    tilt_px: float,
    cattail: bool = False,
) -> None:
    for i in range(height):
        frac = i / max(1, height - 1)
        cur_x = base_x + int(round((frac * frac) * tilt_px))
        y = y_bot - i
        col = "moss_shadow" if i < 4 else ("pine_base" if i < height - 5 else "sage_leaf")
        c.put(cur_x, y, col)
    if cattail:
        cur_x = base_x + int(round(tilt_px))
        ty = y_bot - height
        c.put(cur_x, ty - 1, "sage_leaf")
        for dy in range(0, 4):
            c.put(cur_x, ty + dy, "cedar_base")
            c.put(cur_x + 1, ty + dy, "bark_dark")
        c.put(cur_x, ty + 1, "oak_warm")


def make_scenery_reeds() -> Canvas:
    """4 frames (64x24 px): Swaying reeds & cattails for both left & right riverbanks."""
    frames: List[Canvas] = []
    wind = [-1.0, 0.0, 1.2, 0.2]
    for w in wind:
        c = Canvas(16, 24)
        _draw_swaying_reed(c, 4, 22, 13, tilt_px=-1.5 + w, cattail=False)
        _draw_swaying_reed(c, 7, 22, 17, tilt_px=-0.8 + w, cattail=True)
        _draw_swaying_reed(c, 11, 22, 15, tilt_px=0.8 + w, cattail=False)
        _draw_swaying_reed(c, 13, 22, 11, tilt_px=1.5 + w * 0.8, cattail=False)
        c.outline("ink_plum")
        frames.append(c)
    return assemble_strip(frames)


# =============================================================================
# 5. REUSABLE FOREGROUND MOSSY RIVER BOULDERS (20x16 px, 1 frame)
# Grounds the left shoreline organically onto the flat bottom edge (y_bot=15).
# =============================================================================

def make_scenery_rock_mossy() -> Canvas:
    """20x16 px: Cozy cluster of rounded mossy river stones with crisp water foam base."""
    c = Canvas(20, 16)

    # Back left tall stone
    c.ellipse(6.5, 9.0, 5.2, 4.8, "muted_stone")
    c.ellipse(7.5, 10.2, 4.4, 4.0, "deep_slate")
    c.ellipse(5.5, 7.6, 3.0, 2.4, "muted_stone")
    c.put(4, 6, "parchment_mid")
    c.put(5, 6, "parchment_mid")

    # Front right low smooth boulder
    c.ellipse(12.8, 11.2, 5.0, 3.4, "muted_stone")
    c.ellipse(13.8, 12.0, 4.2, 2.6, "deep_slate")
    c.ellipse(11.6, 10.2, 2.8, 1.8, "muted_stone")
    c.put(10, 9, "parchment_mid")

    # Small pebble tucked bottom-left
    c.ellipse(3.5, 12.5, 2.4, 2.0, "deep_slate")
    c.put(3, 11, "muted_stone")

    # Lush moss caps draping over top of boulders
    for mx in range(3, 10):
        my = 4 if 4 <= mx <= 7 else 5
        c.put(mx, my, "sage_leaf")
        if mx in (4, 6):
            c.put(mx, my - 1, "sprout_tip")
        c.put(mx, my + 1, "pine_base")
    for mx in range(10, 16):
        my = 8 if 11 <= mx <= 14 else 9
        c.put(mx, my, "sage_leaf")
        if mx in (11, 13):
            c.put(mx, my - 1, "sprout_tip")
        c.put(mx, my + 1, "pine_base")

    # Flat bottom alignment at y=14 so boulders sit solidly on bottom bar
    for x in range(2, 18):
        if c.get(x, 13)[3] == 255:
            c.put(x, 14, "deep_slate")

    c.outline("ink_plum")

    # Delicate water foam splash wrapping right side where stones meet river
    c.put(18, 14, "water_foam")
    c.put(17, 14, "water_foam")
    c.put(19, 14, "river_shallow")
    c.put(18, 11, "water_foam")

    return c


# =============================================================================
# 6. CELESTIAL SKY KIT (24x24 px, 4 frames -> 96x24 px)
# No rectangular sky box! Crisp floating celestials for Morning / Evening / Night.
# Frame 0: Warm Morning Sunrise Sun
# Frame 1: Vivid Golden-Coral Sunset Sun
# Frame 2: Cozy Pale Crescent Moon + Tiny Twinkle Stars
# Frame 3: Twinkle Stars alternate phase (used for gentle night sky sparkle)
# =============================================================================

def make_scenery_sky_celestials() -> Canvas:
    """4 frames (96x24 px): Modular Sunrise, Sunset, Moon, and Starlight sprites."""
    frames: List[Canvas] = []

    # Frame 0: Morning Sunrise Sun (soft warm golden disk + crisp ray dashes)
    f0 = Canvas(24, 24)
    f0.ellipse(12, 12, 6.2, 6.2, "amber_gold")
    f0.ellipse(12, 12, 4.6, 4.6, "honey_glow")
    f0.ellipse(11, 11, 2.5, 2.5, "cream_paper")
    # Crisp short pixel rays (cardinal + diagonal dots, no muddy blur)
    for rx, ry in [
        (12, 3), (12, 4), (12, 20), (12, 21),
        (3, 12), (4, 12), (20, 12), (21, 12),
        (5, 5), (6, 6), (18, 6), (19, 5),
        (5, 19), (6, 18), (18, 18), (19, 19),
    ]:
        f0.put(rx, ry, "honey_glow" if (rx + ry) % 2 == 0 else "amber_gold")
    frames.append(f0)

    # Frame 1: Evening Sunset Sun (larger dramatic coral-to-gold setting sun)
    f1 = Canvas(24, 24)
    f1.ellipse(12, 12, 7.6, 7.6, "terracotta")
    f1.ellipse(12, 12, 6.4, 6.4, "coral_fish")
    f1.ellipse(12, 11.5, 4.8, 4.8, "amber_gold")
    f1.ellipse(12, 11, 2.8, 2.6, "honey_glow")
    # Horizontal sunset shimmer bands cutting softly across lower rim
    f1.hline(8, 15, 8, "coral_fish")
    f1.hline(9, 17, 6, "terracotta")
    # Subtle warm halo sparks around sun
    for rx, ry in [(12, 2), (4, 8), (20, 8), (2, 13), (22, 13), (6, 4), (18, 4)]:
        f1.put(rx, ry, "amber_gold")
    frames.append(f1)

    # Frame 2: Night Crescent Moon + small companion stars
    f2 = Canvas(24, 24)
    # Full luminous disk then carve shadow crescent cleanly with transparent pixels
    f2.ellipse(11, 12, 5.4, 5.4, "amber_gold")
    f2.ellipse(10.5, 11.5, 4.8, 4.8, "honey_glow")
    f2.ellipse(10, 11, 3.6, 3.6, "cream_paper")
    for y in range(24):
        for x in range(24):
            # Carve upper-right circle to form crisp crescent
            dx = (x - 13.8) / 4.8
            dy = (y - 10.2) / 4.8
            if dx * dx + dy * dy <= 1.0:
                f2.put(x, y, (0, 0, 0, 0))
    # Outline crescent lightly only on outer shadow pixels? Better: keep glowing moon crisp without harsh dark box,
    # just add 2 delicate twinkling stars beside it!
    f2.put(18, 6, "cream_paper")
    f2.put(18, 5, "honey_glow")
    f2.put(18, 7, "honey_glow")
    f2.put(17, 6, "honey_glow")
    f2.put(19, 6, "honey_glow")
    f2.put(20, 15, "honey_glow")
    f2.put(4, 5, "cream_paper")
    frames.append(f2)

    # Frame 3: Alternate Night Crescent Moon (stars softly twinkling!)
    f3 = Canvas(24, 24)
    f3.ellipse(11, 12, 5.4, 5.4, "amber_gold")
    f3.ellipse(10.5, 11.5, 4.8, 4.8, "honey_glow")
    f3.ellipse(10, 11, 3.6, 3.6, "cream_paper")
    for y in range(24):
        for x in range(24):
            dx = (x - 13.8) / 4.8
            dy = (y - 10.2) / 4.8
            if dx * dx + dy * dy <= 1.0:
                f3.put(x, y, (0, 0, 0, 0))
    # Alternate twinkle phase
    f3.put(18, 6, "honey_glow")
    f3.put(20, 15, "cream_paper")
    f3.put(20, 14, "honey_glow")
    f3.put(20, 16, "honey_glow")
    f3.put(19, 15, "honey_glow")
    f3.put(21, 15, "honey_glow")
    f3.put(4, 5, "amber_gold")
    frames.append(f3)

    return assemble_strip(frames)


# =============================================================================
# 7. COZY DRIFTING PIXEL CLOUDS (24x12 px, 2 frames -> 48x12 px)
# Frame 0: Medium cozy cloud puff
# Frame 1: Small delicate cloud puff
# No sky box — floats cleanly over desktop wallpaper with subtle slate outline.
# =============================================================================

def make_scenery_sky_cloud() -> Canvas:
    """2 frames (48x12 px): Reusable floating pixel clouds (medium & small)."""
    # Frame 0: Medium cloud
    f0 = Canvas(24, 12)
    f0.ellipse(7, 7, 4.2, 2.6, "parchment_mid")
    f0.ellipse(16, 7, 4.4, 2.5, "parchment_mid")
    f0.ellipse(12, 6, 5.2, 3.5, "cream_paper")
    f0.ellipse(7, 6, 3.5, 2.3, "cream_paper")
    f0.ellipse(16, 6, 3.4, 2.1, "cream_paper")
    # Soft flat-ish cloud underside
    f0.hline(5, 9, 14, "parchment_mid")
    f0.hline(7, 9, 10, "water_foam")
    f0.outline("deep_slate")

    # Frame 1: Small airy cloud puff
    f1 = Canvas(24, 12)
    f1.ellipse(9, 7, 3.2, 2.2, "cream_paper")
    f1.ellipse(14, 7, 3.6, 2.4, "cream_paper")
    f1.ellipse(12, 6, 3.2, 2.2, "cream_paper")
    f1.hline(8, 9, 9, "parchment_mid")
    f1.hline(10, 9, 5, "water_foam")
    f1.outline("deep_slate")

    return assemble_strip([f0, f1])


# =============================================================================
# 8. AMBIENT JUMPING RIVER FISH (16x16 px, 6 frames -> 96x16 px)
# Occasional joyful fish arcing gracefully out of the calm water & splashing in!
# Drawn leaping rightward (flip horizontally in engine for leftward arcs).
# =============================================================================

def make_fx_fish_jump() -> Canvas:
    """6 frames (96x16 px): Tiny cozy fish arcing out of water with splash rings."""
    frames: List[Canvas] = []

    # Frame 0: Breaking surface (ripple ring + nose peeking up-right)
    f0 = Canvas(16, 16)
    f0.put(4, 11, "coral_fish")
    f0.put(5, 10, "amber_gold")
    f0.put(5, 11, "cream_paper")
    f0.put(6, 10, "coral_fish")
    f0.outline("ink_plum")
    f0.hline(2, 13, 6, "water_foam")
    f0.put(1, 13, "river_shallow")
    f0.put(8, 13, "river_shallow")
    f0.put(4, 8, "water_foam")
    frames.append(f0)

    # Frame 1: Leaping diagonally up-right + droplets
    f1 = Canvas(16, 16)
    # Tail bottom-left -> curved body -> head top-right
    f1.put(3, 11, "terracotta")
    f1.put(4, 10, "coral_fish")
    f1.put(4, 11, "terracotta")
    f1.put(5, 9, "coral_fish")
    f1.put(5, 10, "amber_gold")
    f1.put(6, 8, "coral_fish")
    f1.put(6, 9, "amber_gold")
    f1.put(6, 10, "cream_paper")
    f1.put(7, 7, "coral_fish")
    f1.put(7, 8, "cream_paper")
    f1.put(8, 7, "amber_gold")
    f1.put(8, 8, "ink_plum")  # tiny cute eye
    f1.outline("ink_plum")
    f1.hline(2, 13, 5, "water_foam")
    f1.put(3, 7, "water_foam")
    f1.put(1, 10, "river_shallow")
    frames.append(f1)

    # Frame 2: Graceful apex arching mid-air
    f2 = Canvas(16, 16)
    # Tail left -> arched back -> head right
    f2.put(3, 6, "terracotta")
    f2.put(4, 5, "terracotta")
    f2.put(4, 6, "coral_fish")
    f2.put(5, 4, "coral_fish")
    f2.put(5, 5, "amber_gold")
    f2.put(6, 3, "coral_fish")
    f2.put(6, 4, "amber_gold")
    f2.put(6, 5, "cream_paper")
    f2.put(7, 3, "coral_fish")
    f2.put(7, 4, "amber_gold")
    f2.put(7, 5, "cream_paper")
    f2.put(8, 3, "coral_fish")
    f2.put(8, 4, "cream_paper")
    f2.put(9, 4, "amber_gold")
    f2.put(9, 5, "ink_plum")  # eye
    f2.put(10, 5, "coral_fish")
    f2.outline("ink_plum")
    f2.put(4, 10, "water_foam")
    f2.put(6, 12, "river_shallow")
    frames.append(f2)

    # Frame 3: Diving nose-first down-right
    f3 = Canvas(16, 16)
    f3.put(6, 5, "terracotta")
    f3.put(7, 6, "coral_fish")
    f3.put(8, 6, "coral_fish")
    f3.put(8, 7, "amber_gold")
    f3.put(9, 7, "coral_fish")
    f3.put(9, 8, "amber_gold")
    f3.put(9, 9, "cream_paper")
    f3.put(10, 8, "coral_fish")
    f3.put(10, 9, "cream_paper")
    f3.put(10, 10, "amber_gold")
    f3.put(11, 9, "coral_fish")
    f3.put(11, 10, "ink_plum")  # eye
    f3.put(11, 11, "amber_gold")
    f3.outline("ink_plum")
    f3.put(8, 4, "water_foam")
    frames.append(f3)

    # Frame 4: Tail fin slipping under + crisp mini splash crown
    f4 = Canvas(16, 16)
    f4.put(10, 11, "terracotta")
    f4.put(11, 11, "coral_fish")
    f4.put(11, 12, "terracotta")
    f4.outline("ink_plum")
    f4.hline(8, 13, 7, "water_foam")
    f4.put(8, 10, "water_foam")
    f4.put(10, 8, "water_foam")
    f4.put(13, 9, "water_foam")
    f4.put(14, 11, "river_shallow")
    frames.append(f4)

    # Frame 5: Expanding quiet surface ripple ring
    f5 = Canvas(16, 16)
    f5.hline(8, 12, 6, "river_shallow")
    f5.hline(7, 13, 8, "water_foam")
    f5.hline(9, 14, 4, "river_shallow")
    f5.put(6, 13, "river_shallow")
    f5.put(15, 13, "river_shallow")
    frames.append(f5)

    return assemble_strip(frames)


# =============================================================================
# 9. MASCOT FROG "SI KODOCK" (16x16 px, 6 frames -> 96x16 px)
# Cute cozy green frog that occasionally perches on the left rock or dock edge,
# croaks cutely, then leaps in a parabolic arc into the river with a plop!
# Frame 0: Sitting idle (facing right)
# Frame 1: Cute croak (puffed cream throat!)
# Frame 2: Crouch anticipation (ready to spring!)
# Frame 3: Mid-air leap ascending (stretched hind legs!)
# Frame 4: Mid-air leap descending (diving toward water!)
# Frame 5: Water plop splash!
# =============================================================================

def make_fx_frog() -> Canvas:
    """6 frames (96x16 px): Adorable Codock mascot frog sitting, croaking, leaping & splashing."""
    frames: List[Canvas] = []

    # Frame 0: Sitting perched cutely (facing right)
    f0 = Canvas(16, 16)
    # Chubby frog body (bright sprout_tip back + sage_leaf mid + pine_base shadow)
    f0.ellipse(7.5, 10.6, 4.1, 2.8, "sage_leaf")
    f0.ellipse(6.4, 11.4, 3.1, 2.1, "pine_base")
    f0.ellipse(7.8, 9.3, 3.0, 1.6, "sprout_tip")
    # Bright cream belly/chest on front-right for crisp contrast
    f0.rect(9, 10, 3, 3, "cream_paper")
    f0.put(10, 12, "honey_glow")
    # Cute rosy cheek dot!
    f0.put(10, 9, "coral_fish")
    # Folded hind leg & little front paw
    f0.ellipse(5.0, 12.1, 2.2, 1.5, "pine_base")
    f0.put(4, 13, "moss_shadow")
    f0.put(5, 13, "sprout_tip")
    f0.put(10, 13, "sprout_tip")
    f0.put(11, 13, "sage_leaf")
    # Cute big bright perched frog eyes (connected cleanly into head!)
    f0.rect(7, 6, 5, 3, "sprout_tip")
    f0.rect(8, 6, 2, 2, "cream_paper")
    f0.rect(10, 6, 2, 2, "cream_paper")
    f0.put(9, 7, "ink_plum")   # pupil
    f0.put(11, 7, "ink_plum")  # pupil
    f0.outline("ink_plum")
    frames.append(f0)

    # Frame 1: Cute Croak! (throat bubble puffed with honey_glow/cream_paper + happy squint)
    f1 = Canvas(16, 16)
    f1.ellipse(7.5, 10.6, 4.1, 2.8, "sage_leaf")
    f1.ellipse(6.4, 11.4, 3.1, 2.1, "pine_base")
    f1.ellipse(7.8, 9.3, 3.0, 1.6, "sprout_tip")
    # Puffed adorable vocal sac!
    f1.ellipse(11.6, 10.7, 2.3, 1.9, "honey_glow")
    f1.ellipse(11.8, 10.3, 1.5, 1.2, "cream_paper")
    f1.put(10, 9, "coral_fish")
    # Folded hind leg & front paw
    f1.ellipse(5.0, 12.1, 2.2, 1.5, "pine_base")
    f1.put(4, 13, "moss_shadow")
    f1.put(5, 13, "sprout_tip")
    f1.put(10, 13, "sage_leaf")
    # Connected happy squinting eyes
    f1.rect(7, 6, 5, 3, "sprout_tip")
    f1.put(8, 6, "cream_paper")
    f1.put(10, 6, "cream_paper")
    f1.put(8, 7, "ink_plum")
    f1.put(9, 7, "ink_plum")
    f1.put(11, 7, "ink_plum")
    f1.outline("ink_plum")
    frames.append(f1)

    # Frame 2: Crouch anticipation (squashed low, coiled to jump!)
    f2 = Canvas(16, 16)
    f2.ellipse(7.5, 11.6, 4.4, 2.2, "sage_leaf")
    f2.ellipse(6.4, 12.2, 3.4, 1.7, "pine_base")
    f2.hline(5, 10, 5, "sprout_tip")
    f2.rect(9, 11, 3, 2, "cream_paper")
    f2.put(10, 10, "coral_fish")
    f2.put(4, 13, "moss_shadow")
    f2.put(11, 13, "sprout_tip")
    # Lowered focused eyes
    f2.rect(7, 8, 5, 2, "sprout_tip")
    f2.put(8, 8, "cream_paper")
    f2.put(10, 8, "cream_paper")
    f2.put(9, 9, "ink_plum")
    f2.put(11, 9, "ink_plum")
    f2.outline("ink_plum")
    frames.append(f2)

    # Frame 3: Mid-air leap ascending (body angled up-right, hind legs kicked back!)
    f3 = Canvas(16, 16)
    # Stretched kicking hind legs bottom-left
    f3.line(2, 12, 6, 9, "pine_base")
    f3.line(3, 13, 7, 10, "sprout_tip")
    f3.put(2, 13, "moss_shadow")
    # Torso arcing up-right
    f3.ellipse(8.2, 8.0, 3.3, 2.3, "sprout_tip")
    f3.ellipse(7.6, 8.6, 2.5, 1.6, "sage_leaf")
    f3.put(9, 9, "cream_paper")
    f3.put(10, 9, "cream_paper")
    f3.put(10, 8, "honey_glow")
    # Outstretched front paws reaching up-right
    f3.line(10, 7, 13, 5, "sprout_tip")
    f3.put(12, 8, "sage_leaf")
    # Bright eye
    f3.put(9, 5, "cream_paper")
    f3.put(10, 5, "cream_paper")
    f3.put(10, 6, "ink_plum")
    f3.outline("ink_plum")
    frames.append(f3)

    # Frame 4: Mid-air leap descending (diving smoothly forward-down into water!)
    f4 = Canvas(16, 16)
    # Trailing hind legs upper-left
    f4.line(2, 5, 6, 7, "pine_base")
    f4.line(3, 4, 7, 6, "sprout_tip")
    # Sleek diving torso
    f4.ellipse(8.2, 8.2, 3.3, 2.2, "sprout_tip")
    f4.ellipse(7.6, 8.6, 2.4, 1.5, "sage_leaf")
    f4.put(8, 9, "cream_paper")
    f4.put(9, 10, "cream_paper")
    f4.put(9, 9, "honey_glow")
    # Front paws reaching down-right toward water
    f4.line(10, 9, 13, 12, "sprout_tip")
    f4.put(12, 10, "sage_leaf")
    # Bright eye looking down at splash zone
    f4.put(10, 6, "cream_paper")
    f4.put(11, 7, "cream_paper")
    f4.put(11, 8, "ink_plum")
    f4.outline("ink_plum")
    frames.append(f4)

    # Frame 5: Cute water plop splash!
    f5 = Canvas(16, 16)
    f5.hline(3, 13, 10, "water_foam")
    f5.hline(5, 14, 6, "river_shallow")
    f5.put(4, 11, "water_foam")
    f5.put(5, 9, "water_foam")
    f5.put(7, 8, "river_shallow")
    f5.put(9, 7, "water_foam")
    f5.put(11, 9, "water_foam")
    f5.put(12, 11, "river_shallow")
    f5.put(7, 12, "water_foam")
    f5.put(8, 12, "water_foam")
    frames.append(f5)

    return assemble_strip(frames)


# =============================================================================
# 10. REUSABLE MINI-BIOME NOTCH PROPS & OVERHANGING FOLIAGE (Multi-Biome Ready)
# Used across Top Organic Biome Strip, Slim Side Tab, and Bottom Promenade.
# =============================================================================

def make_prop_mini_rock() -> Canvas:
    """1 frame (16x12 px): Mossy river stone with tiny grass sprout."""
    c = Canvas(16, 12)
    c.blit_grid([
        "................",
        "......K.........",
        ".....KlK........",
        "....KLLKK.......",
        "...KGLlKMMKK....",
        "..KGGKMMSSMMK...",
        ".KMMKMMSSSMMMK..",
        ".KMMMMSSSMMMMK..",
        "KSSMMSSSSSSMMMK.",
        "KSSSSSSSSSSSSSK.",
        ".KKKKKKKKKKKKK..",
        "................",
    ])
    return c


def make_prop_mini_tuft() -> Canvas:
    """2 frames (32x12 px): Gently swaying riverside grass tuft with tiny pebble."""
    f0 = Canvas(16, 12)
    f0.blit_grid([
        "....K....K......",
        "...KlK..KlK.....",
        "...KLK..KLK..K..",
        ".K.KLK.KLK..KlK.",
        "KlKKGLKKGLK.KLK.",
        "KLKGGGLGGLKKGLK.",
        ".KGGGLGGLGGLGK..",
        "..KGGgGGgGGGK...",
        "..KgKgKKgKKgK...",
        "..KMMKggKMMK....",
        "...KKKKKKKK.....",
        "................",
    ])
    f1 = Canvas(16, 12)
    f1.blit_grid([
        ".....K....K.....",
        "....KlK..KlK....",
        "...KLK..KLK...K.",
        "..KKLK.KLK...KlK",
        ".KlKGLKKGLK..KLK",
        ".KLKGGGLGGLKKGLK",
        "..KGGGLGGLGGLGK.",
        "..KGGgGGgGGGK...",
        "..KgKgKKgKKgK...",
        "..KMMKggKMMK....",
        "...KKKKKKKK.....",
        "................",
    ])
    return assemble_strip([f0, f1])


def make_scenery_mini_pine() -> Canvas:
    """2 frames (32x22 px): Compact swaying lush riverside pine for overhanging Top Notch."""
    frames: List[Canvas] = []
    for top_dx in (0, 1):
        c = Canvas(16, 22)
        c.rect(7, 15, 2, 5, "cedar_base")
        c.vline(8, 15, 5, "bark_dark")
        # Tier 3 (wide bottom boughs)
        c.ellipse(8, 14, 6.2, 3.0, "moss_shadow")
        c.ellipse(7, 13, 5.4, 2.5, "pine_base")
        c.ellipse(6, 12, 3.4, 1.5, "sage_leaf")
        # Tier 2 (mid boughs)
        c.ellipse(8 + top_dx, 9, 4.8, 2.8, "moss_shadow")
        c.ellipse(7 + top_dx, 8, 4.2, 2.4, "pine_base")
        c.ellipse(6 + top_dx, 7, 2.6, 1.4, "sage_leaf")
        c.put(5 + top_dx, 7, "sprout_tip")
        # Tier 1 (top spire)
        c.ellipse(8 + top_dx, 5, 3.0, 2.4, "pine_base")
        c.ellipse(7 + top_dx, 4, 2.0, 1.8, "sage_leaf")
        c.put(7 + top_dx, 2, "sprout_tip")
        c.put(8 + top_dx, 3, "sprout_tip")
        # Wild berry & blossom accents
        c.put(10, 13, "soft_berry")
        c.put(5, 11, "cream_paper")
        c.outline("ink_plum")
        frames.append(c)
    return assemble_strip(frames)


def make_scenery_hanging_vines() -> Canvas:
    """2 frames (48x10 px): Organic overhanging mossy lip + swaying dangling vines."""
    frames: List[Canvas] = []
    for sway in (0, 1):
        c = Canvas(24, 10)
        for x in range(2, 22):
            c.put(x, 1, "sage_leaf" if x % 3 != 0 else "sprout_tip")
            c.put(x, 2, "pine_base" if x % 2 == 0 else "moss_shadow")
        sprigs = [
            (4, 3, 4, "sage_leaf", "sprout_tip"),
            (8, 3, 2, "pine_base", "sage_leaf"),
            (13, 3, 5, "pine_base", "sprout_tip"),
            (18, 3, 3, "sage_leaf", "honey_glow"),
        ]
        for sx, sy, slen, mid_col, tip_col in sprigs:
            for i in range(slen):
                dx = ((i + sway) % 2) if (i >= 1 and slen >= 3) else 0
                col = tip_col if i == slen - 1 else mid_col
                c.put(sx + dx, sy + i, col)
        c.put(5 + sway, 4, "cream_paper")
        c.outline("ink_plum")
        frames.append(c)
    return assemble_strip(frames)


def make_prop_mini_dock() -> Canvas:
    """1 frame (54x16 px): Cozy wooden pier deck for Bottom Taskbar Angler Promenade."""
    c = Canvas(54, 16)
    c.hline(3, 2, 48, "ink_plum")
    c.rect(3, 3, 48, 2, "oak_warm")
    c.hline(4, 3, 46, "sand_highlight")
    c.rect(3, 5, 48, 2, "cedar_base")
    c.hline(3, 7, 48, "bark_dark")
    c.hline(3, 8, 48, "ink_plum")
    for sx in (11, 20, 29, 38, 46):
        c.vline(sx, 3, 5, "bark_dark")
    # Left bollard post
    c.rect(4, 0, 5, 4, "ink_plum")
    c.rect(5, 1, 3, 3, "oak_warm")
    c.hline(5, 1, 3, "sand_highlight")
    # Support pilings descending into taskbar water rim
    for px0 in (7, 24, 42):
        c.rect(px0, 8, 5, 7, "ink_plum")
        c.rect(px0 + 1, 8, 2, 6, "cedar_base")
        c.vline(px0 + 3, 8, 6, "bark_dark")
    # Crossbeam under deck
    c.rect(12, 9, 30, 2, "bark_dark")
    c.hline(12, 9, 30, "cedar_base")
    # Subtle water shimmer & foam rim right along taskbar bottom edge
    c.hline(2, 14, 50, "river_deep")
    c.hline(6, 14, 12, "river_mid")
    c.hline(23, 14, 14, "river_mid")
    c.hline(8, 13, 6, "water_foam")
    c.hline(25, 13, 5, "water_foam")
    c.hline(41, 13, 7, "water_foam")
    c.hline(1, 15, 52, "ink_plum")
    c.vline(2, 3, 5, "ink_plum")
    c.vline(51, 3, 5, "ink_plum")
    return c

