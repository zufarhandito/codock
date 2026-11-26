"""Hand-crafted pixel art for Boat (1) and Organic Riverbank Scenery (4)."""

from __future__ import annotations
import math
from typing import List, Tuple
from palette import C, Canvas, TRANSPARENT, assemble_strip


# =============================================================================
# C. BOAT (48x24 px, 2 frames -> 96x24 px)
# Anchored at (48, 48) in 180x90 diorama. No water, no character.
# =============================================================================

def make_boat_starter_bob() -> Canvas:
    """2 frames (96x24 px): Rustic 2.5D wooden rowboat with center bench & tucked oar."""
    f0 = Canvas(48, 24)

    # 1. Back rim (far gunwale)
    for x in range(5, 43):
        curve = 1 if (x < 9 or x > 39) else 0
        y = 5 - curve
        f0.put(x, y, "cedar_base")
        f0.put(x, y + 1, "bark_dark")

    # 2. Interior cavity (2.5D depth)
    for y in range(6, 11):
        inset = max(0, (y - 6) // 2)
        for x in range(6 + inset, 42 - inset):
            f0.put(x, y, "bark_dark")
    for x in range(10, 38):
        f0.put(x, 9, "cedar_base" if x % 4 != 0 else "bark_dark")

    # 3. Center wooden bench
    f0.rect(18, 6, 13, 2, "oak_warm")
    f0.hline(19, 6, 11, "sand_highlight")
    f0.hline(18, 8, 13, "cedar_base")
    f0.hline(18, 9, 13, "bark_dark")

    # 4. Bow & stern mini seats
    f0.rect(7, 7, 5, 2, "cedar_base")
    f0.hline(8, 7, 3, "oak_warm")
    f0.rect(36, 7, 5, 2, "cedar_base")
    f0.hline(37, 7, 3, "oak_warm")

    # 5. Exterior side hull planks
    for y in range(10, 19):
        t = y - 10
        left_x = 3 + (t * t) // 10
        right_x = 44 - (t * t) // 12
        for x in range(left_x, right_x + 1):
            if y == 10:
                col = "sand_highlight" if x < 28 else "oak_warm"
            elif y in (11, 12):
                col = "oak_warm" if x < 34 else "cedar_base"
            elif y == 13:
                col = "bark_dark"
            elif y in (14, 15):
                col = "cedar_base" if x < 38 else "bark_dark"
            elif y == 16:
                col = "bark_dark"
            else:
                col = "bark_dark"
            f0.put(x, y, col)

    for x in range(3, 8):
        f0.put(x, 8 + (x - 3) // 2, "sand_highlight")
        f0.put(x, 9 + (x - 3) // 2, "oak_warm")
    for x in range(40, 45):
        f0.put(x, 10 - (x - 40) // 2, "oak_warm")
        f0.put(x, 11 - (x - 40) // 2, "cedar_base")

    for vx in (14, 24, 34):
        f0.put(vx, 11, "cedar_base")
        f0.put(vx, 12, "cedar_base")
        f0.put(vx, 14, "bark_dark")
        f0.put(vx, 15, "bark_dark")

    # 6. Tucked wooden oar resting cleanly along front starboard gunwale
    f0.line(20, 11, 36, 12, "sand_highlight")
    f0.line(20, 12, 36, 13, "cedar_base")
    f0.put(27, 10, "deep_slate")
    f0.put(27, 11, "muted_stone")
    f0.rect(36, 11, 6, 3, "oak_warm")
    f0.hline(37, 11, 4, "sand_highlight")
    f0.hline(36, 13, 6, "cedar_base")
    f0.put(42, 12, "oak_warm")

    f0.outline("ink_plum")
    f1 = f0.shifted(0, 1)
    return assemble_strip([f0, f1])


def make_boat_cedar_bob() -> Canvas:
    """2 frames (96x24 px): Lv.2 Cedar Skiff with sage-cloth stern pack, brass trim & sturdy planks."""
    f0 = Canvas(48, 24)

    # 1. Back rim with warm oak & amber brass corner rivets
    for x in range(4, 44):
        curve = 1 if (x < 9 or x > 39) else 0
        y = 5 - curve
        f0.put(x, y, "oak_warm")
        f0.put(x, y + 1, "cedar_base")
    f0.put(5, 4, "amber_gold")
    f0.put(42, 4, "amber_gold")

    # 2. Interior cavity
    for y in range(6, 11):
        inset = max(0, (y - 6) // 2)
        for x in range(6 + inset, 42 - inset):
            f0.put(x, y, "bark_dark")
    for x in range(10, 38):
        f0.put(x, 9, "cedar_base" if x % 3 != 0 else "bark_dark")

    # 3. Cushioned denim center seat
    f0.rect(18, 6, 13, 2, "denim_cozy")
    f0.hline(19, 6, 11, "river_shallow")
    f0.hline(18, 8, 13, "oak_warm")
    f0.hline(18, 9, 13, "cedar_base")

    # 4. Bow seat & cozy sage fishing crate at stern
    f0.rect(7, 7, 5, 2, "oak_warm")
    f0.hline(8, 7, 3, "sand_highlight")
    f0.rect(35, 5, 7, 4, "pine_base")
    f0.hline(36, 5, 5, "sage_leaf")
    f0.put(38, 6, "amber_gold")  # brass clasp

    # 5. Polished cedar & cream-trim exterior hull
    for y in range(10, 19):
        t = y - 10
        left_x = 2 + (t * t) // 10
        right_x = 45 - (t * t) // 11
        for x in range(left_x, right_x + 1):
            if y == 10:
                col = "cream_paper" if x < 30 else "parchment_mid"
            elif y == 11:
                col = "terracotta" if x < 36 else "cedar_base"
            elif y == 12:
                col = "oak_warm" if x < 34 else "cedar_base"
            elif y == 13:
                col = "bark_dark"
            elif y in (14, 15):
                col = "cedar_base" if x < 38 else "bark_dark"
            else:
                col = "bark_dark"
            f0.put(x, y, col)

    # Swept bow & stern rails
    for x in range(2, 8):
        f0.put(x, 8 + (x - 2) // 2, "cream_paper")
        f0.put(x, 9 + (x - 2) // 2, "terracotta")
    for x in range(40, 46):
        f0.put(x, 10 - (x - 40) // 2, "parchment_mid")
        f0.put(x, 11 - (x - 40) // 2, "cedar_base")

    # Brass hull trim pins
    for vx in (12, 24, 35):
        f0.put(vx, 11, "amber_gold")
        f0.put(vx, 14, "bark_dark")

    # Tucked oar with amber ferrule
    f0.line(20, 12, 36, 13, "sand_highlight")
    f0.put(27, 11, "amber_gold")
    f0.rect(36, 12, 6, 3, "oak_warm")
    f0.hline(37, 12, 4, "cream_paper")

    f0.outline("ink_plum")
    f1 = f0.shifted(0, 1)
    return assemble_strip([f0, f1])


def make_boat_lantern_bob() -> Canvas:
    """2 frames (96x24 px): Lv.3 River Lantern Sampan with curved prow, berry-gold trim & bow lantern."""
    f0 = Canvas(48, 24)

    # 1. Curved sampan back gunwale
    for x in range(4, 44):
        curve = 2 if (x < 7 or x > 41) else (1 if (x < 10 or x > 38) else 0)
        y = 5 - curve
        f0.put(x, y, "amber_gold")
        f0.put(x, y + 1, "cedar_base")

    # 2. Interior cavity
    for y in range(6, 11):
        inset = max(0, (y - 6) // 2)
        for x in range(6 + inset, 42 - inset):
            f0.put(x, y, "bark_dark")
    for x in range(10, 38):
        f0.put(x, 9, "cedar_base" if x % 3 != 0 else "bark_dark")

    # 3. Plush soft-berry cushioned bench with gold trim
    f0.rect(18, 6, 13, 2, "soft_berry")
    f0.hline(19, 6, 11, "coral_fish")
    f0.hline(18, 8, 13, "amber_gold")
    f0.hline(18, 9, 13, "bark_dark")

    # 4. Stern golden tackle box
    f0.rect(35, 6, 6, 3, "oak_warm")
    f0.hline(36, 6, 4, "amber_gold")

    # 5. Curved ornate sampan hull (cream top rail, deep slate lacquer + amber gold wave trim)
    for y in range(10, 19):
        t = y - 10
        left_x = 2 + (t * t) // 10
        right_x = 45 - (t * t) // 11
        for x in range(left_x, right_x + 1):
            if y == 10:
                col = "amber_gold" if x % 4 == 0 else "cream_paper"
            elif y == 11:
                col = "soft_berry" if x < 37 else "bark_dark"
            elif y == 12:
                col = "amber_gold" if (x % 5 == 0) else "deep_slate"
            elif y in (13, 14):
                col = "deep_slate" if x < 39 else "bark_dark"
            elif y == 15:
                col = "cedar_base"
            else:
                col = "bark_dark"
            f0.put(x, y, col)

    # Graceful upturned bow & stern finials
    f0.rect(2, 6, 3, 4, "cedar_base")
    f0.put(2, 5, "amber_gold")
    f0.put(3, 6, "cream_paper")
    f0.rect(43, 6, 3, 4, "cedar_base")
    f0.put(45, 5, "amber_gold")

    # Warm glowing mini bow-lantern hanging from prow!
    f0.put(1, 7, "deep_slate")
    f0.rect(1, 8, 3, 4, "amber_gold")
    f0.put(2, 9, "honey_glow")
    f0.put(2, 10, "cream_paper")

    f0.outline("ink_plum")
    f1 = f0.shifted(0, 1)
    # Subtle warm flicker on bow lantern in frame 1
    f1.put(2, 10, "honey_glow")
    f1.put(2, 11, "cream_paper")
    return assemble_strip([f0, f1])



# =============================================================================
# D0. CRAGGY ROCKY CLIFF MOUNTAINS & OFF-CENTER GORGE (180x44 px, 1 frame)
# Anchored at (0, 14) -> spans y_screen=14..57.
# Hand-sculpted polygonal rocky cliffs (ZERO smooth Gaussian blobs!):
#   - Rugged left rocky bluff (x=10..44) with stepped cliff ledges
#   - Off-center scenic river gorge (x=40..62) where river winds & Sun peeks!
#   - Dramatic asymmetric craggy peak massif on center-right (x=60..164)
#     with faceted lit/shadow cliff faces, rock fissures, and pine ledges!
# =============================================================================

def _interp_polyline(pts: list[tuple[int, int]], x: int) -> int:
    """Piecewise-linear height profile for crisp angular rocky cliff silhouettes."""
    if x < pts[0][0] or x > pts[-1][0]:
        return 44
    for i in range(len(pts) - 1):
        x0, y0 = pts[i]
        x1, y1 = pts[i + 1]
        if x0 <= x <= x1:
            if x1 == x0:
                return y0
            t = (x - x0) / (x1 - x0)
            return int(round(y0 + (y1 - y0) * t))
    return 44


def make_scenery_river_mountains() -> Canvas:
    """180x44 px: Angular rocky cliff mountains framing an off-center river gorge."""
    art = Canvas(180, 44)

    # 1. Far faint misty peak peeking low behind the off-center gorge (x=42..66)
    gorge_far_pts = [
        (40, 39), (47, 32), (52, 30), (57, 33), (64, 38),
    ]
    for x in range(40, 65):
        ty = _interp_polyline(gorge_far_pts, x)
        for y in range(ty, 40):
            col = "river_shallow" if (y == ty and x < 52) else (
                "denim_cozy" if x < 52 else "muted_stone"
            )
            art.put(x, y, col)

    # 2. Left Rugged Rocky Bluff (x=11..45) — steep angular cliff overlooking gorge
    left_cliff_pts = [
        (11, 36), (17, 27), (22, 24), (26, 18), (31, 16),
        (34, 18), (37, 23), (40, 26), (43, 33), (46, 39),
    ]
    for x in range(11, 47):
        ty = _interp_polyline(left_cliff_pts, x)
        if ty >= 40:
            continue
        for y in range(ty, 40):
            depth = y - ty
            # Jagged angular cliff ridge descending from summit (31, 16)
            spine_x = 31 + int((y - 16) * 0.22) + (1 if y >= 24 else 0)
            is_lit = x < spine_x
            is_rim = depth == 0 and is_lit and ty <= 24
            if x == spine_x and depth >= 2 and y < 34:
                col = "ink_plum" if (y % 4 != 0) else "deep_slate"
            elif is_rim:
                col = "parchment_mid" if ty <= 20 else "muted_stone"
            elif is_lit:
                col = "muted_stone" if depth <= 9 else "denim_cozy"
            else:
                col = "deep_slate" if depth <= 8 else "river_deep"
            art.put(x, y, col)

    # 3. Hero Asymmetric Craggy Cliff Massif (center-right: x=59..163)
    #    Bold angular polygonal cliff facets, sheer rock faces & craggy ridge spines!
    hero_cliff_pts = [
        (59, 38), (64, 31), (69, 28), (74, 21), (78, 19),
        (82, 23), (86, 22), (93, 14), (99, 12), (105, 6),
        (110, 5), (114, 9), (118, 11), (122, 17), (127, 15),
        (132, 13), (136, 17), (141, 20), (146, 24), (152, 26),
        (158, 32), (163, 38),
    ]
    for x in range(59, 164):
        ty = _interp_polyline(hero_cliff_pts, x)
        if ty >= 40:
            continue
        for y in range(ty, 40):
            depth = y - ty
            # Primary jagged ridge spines separating sunlit left rock faces from steep shadowed right faces
            sp1 = 78 + int((y - 19) * 0.25)
            # Main summit ridge zig-zags sharply down like a real rocky cliff spine!
            sp_main = 110 + int((y - 5) * 0.34) + (-2 if 13 <= y <= 20 else (1 if y >= 25 else 0))
            # Secondary protruding rock buttress on the left sunlit face (creates dramatic 3D cliff step!)
            buttress_l = 96 + int((y - 13) * 0.16)
            buttress_r = 102 + int((y - 13) * 0.24)
            # East secondary crag spine
            sp3 = 132 + int((y - 13) * 0.28)

            in_left_shadow_wedge = (buttress_l <= x < buttress_r) and (y >= 16) and (y <= 32)
            in_sub_lit_facet = (buttress_r <= x < sp_main) and (y >= 15)

            is_lit = (
                (x < sp1 and x < 84)
                or (84 <= x < buttress_l and y >= 14)
                or (84 <= x < sp_main and y < 16)
                or in_sub_lit_facet
                or (122 <= x < sp3)
            )
            if in_left_shadow_wedge:
                is_lit = False

            # Crisp angular ridge-line shadow creases (organic diagonal crags, no horizontal stripes)
            is_crease = (
                (x == sp_main and depth >= 2 and y < 33)
                or (x == buttress_l and 17 <= y <= 30 and y % 4 != 0)
                or (x == sp3 and 15 <= y <= 28 and y % 4 != 0)
            )

            if is_crease:
                col = "ink_plum" if (y % 3 != 0) else "deep_slate"
            elif depth == 0:
                if is_lit and ty <= 16:
                    col = "parchment_mid"
                elif is_lit:
                    col = "muted_stone"
                else:
                    col = "deep_slate"
            elif depth == 1 and is_lit and ty <= 14:
                col = "parchment_mid" if (x % 3 != 0) else "muted_stone"
            elif is_lit:
                if in_sub_lit_facet and depth <= 10:
                    col = "muted_stone" if (y < 23) else "denim_cozy"
                elif depth <= 6 and ty <= 18:
                    col = "muted_stone"
                elif depth <= 13:
                    col = "muted_stone" if (x < sp_main - 4) else "denim_cozy"
                else:
                    col = "denim_cozy"
            else:
                if in_left_shadow_wedge:
                    col = "deep_slate" if (x > buttress_l + 1) else "river_deep"
                elif depth <= 11:
                    col = "deep_slate"
                else:
                    col = "river_deep"

            art.put(x, y, col)

    # 4. Lush forested cliff ledges & wooded foothill clumps clinging to the rock base!
    #    Gives rich verdant depth bridging the rocky cliffs into the lush riverbank trees.
    cliff_foliage_clusters = [
        # Left bluff mossy pine tufts
        (16, 33, 6.0, 4.0), (24, 31, 6.5, 4.5), (32, 34, 5.5, 3.8),
        # Center-right lush hillside treeline carpeting base of hero cliff
        (67, 35, 6.2, 4.0), (77, 32, 7.2, 4.8), (88, 30, 8.0, 5.4),
        (100, 31, 8.2, 5.2), (112, 29, 8.5, 5.6), (124, 30, 8.0, 5.2),
        (136, 31, 7.8, 5.0), (148, 32, 7.5, 4.8), (157, 35, 5.8, 4.0),
        # Small hardy pine/moss tufts perched on upper rocky shelves!
        (85, 24, 3.5, 2.0), (122, 20, 3.8, 2.2), (144, 25, 4.0, 2.2),
    ]
    for cx, cy, rx, ry in cliff_foliage_clusters:
        art.ellipse(cx, cy + 1, rx, ry, "moss_shadow")
        art.ellipse(cx, cy, rx * 0.9, ry * 0.85, "pine_base")
        art.ellipse(cx - rx * 0.18, cy - ry * 0.25, rx * 0.62, ry * 0.55, "sage_leaf")
        art.put(int(cx - rx * 0.25), int(cy - ry * 0.45), "sprout_tip")
        art.put(int(cx), int(cy - ry * 0.50), "sprout_tip")

    # 5. Crisp 1px Ink Plum outline along exposed rocky peaks & foliage silhouettes
    art.outline("ink_plum")

    # Trim bottom 4px cleanly so cliff base merges seamlessly behind riverbanks
    for x in range(180):
        for y in range(40, 44):
            art.put(x, y, (0, 0, 0, 0))

    return art


# =============================================================================
# D1. MIDGROUND ORGANIC RIVERBANKS & OFF-CENTER RIVER BEND (180x90 px, 1 frame)
# Anchored at (0, 0). Upper sky stays 100% transparent!
# Features:
#   - OFF-CENTER river gorge exiting on the mid-left (x=42..56 at y=46),
#     curving gracefully diagonally down-right into the open river (x=24..98 at y=55)!
#   - Wide lush rocky/mossy right-center bank (x=86..174) packed with stones & moss
#   - Lush organic left promontory bank (x=4..42) — ZERO flat vertical side cut!
# =============================================================================

def _river_bend_bounds(y: int) -> tuple[int, int]:
    """Return (x_left, x_right) of the off-center winding river channel for y in 46..55."""
    # t=0 at distant left-mid gorge mouth (y=46), t=1 at foreground river join (y=55)
    t = max(0.0, min(1.0, (y - 46.0) / 9.0))
    # Curves gracefully from gorge mouth (center=49) diagonally rightward (center=62)
    center = 49.0 + 13.0 * (t ** 1.15) - 3.0 * math.sin(t * math.pi)
    half_w = 6.5 + 31.5 * (t ** 1.30)
    return int(round(center - half_w)), int(round(center + half_w))


def make_scenery_river_bg() -> Canvas:
    """180x90 px: Organic lush riverbanks + off-center winding river gorge."""
    art = Canvas(180, 90)

    # 1. Distant off-center winding river channel (y=46..55)
    for y in range(46, 56):
        xl, xr = _river_bend_bounds(y)
        span = max(1, xr - xl)
        for x in range(xl - 1, xr + 2):
            if 0 <= x < 180:
                if y <= 47:
                    col = "water_foam" if ((x - xl) % 5 < 3) else "river_shallow"
                elif y <= 50:
                    col = "river_shallow" if ((x + y) % 7 != 0) else "water_foam"
                elif y <= 52:
                    col = "river_shallow" if (xl + span * 0.18 <= x <= xr - span * 0.18) else "river_mid"
                else:
                    col = "river_mid" if ((x + y) % 9 != 0) else "river_shallow"
                art.put(x, y, col)

    # 2. Left organic lush promontory bank (x=4..42, flanking left of the river gorge)
    for y in range(45, 58):
        bend_xl, _ = _river_bend_bounds(min(y, 55))
        outer_x = int(round(11.0 - 6.0 * min(1.0, (y - 45) / 10.0)))
        for x in range(outer_x, bend_xl + 1):
            t_in = (x - outer_x) / max(1.0, (bend_xl - outer_x))
            crest_y = int(round(46.0 + 5.0 * (t_in ** 1.3) - 1.5 * math.sin(t_in * math.pi)))
            if y < crest_y:
                continue
            depth = y - crest_y
            if x >= bend_xl - 1:
                col = "moss_shadow"
            elif depth == 0:
                col = "sprout_tip" if (x % 3 != 0) else "sage_leaf"
            elif depth <= 2:
                col = "sage_leaf" if ((x + y) % 4 != 0) else "pine_base"
            elif depth <= 5:
                col = "pine_base" if ((x + y) % 3 != 0) else "moss_shadow"
            else:
                col = "moss_shadow"
            art.put(x, y, col)

    # Lower-left earthy bank backing (x=4..16, y=55..85) behind foreground rocks/bush
    for y in range(55, 86):
        t = (y - 55) / 30.0
        xl = int(round(6.0 - 2.0 * math.sin(t * math.pi)))
        xr = int(round(17.0 - 4.0 * t))
        for x in range(xl, xr + 1):
            if x == xl:
                col = "pine_base"
            elif x <= xl + 4:
                col = "moss_shadow" if (y % 3 != 0) else "pine_base"
            else:
                col = "deep_slate" if (y > 68) else "moss_shadow"
            art.put(x, y, col)

    # 3. Wide Center-Right & Right lush grassy riverbank embankment (flanking right of gorge!)
    #    Spans from gorge mouth x=56..174, tapering cleanly inside x<=174 (zero flat edge cut!)
    for y in range(44, 58):
        _, bend_xr = _river_bend_bounds(min(y, 55))
        outer_x = int(round(166.0 + 7.0 * min(1.0, (y - 44) / 11.0)))
        for x in range(bend_xr, outer_x + 1):
            t_in = (x - bend_xr) / max(1.0, (outer_x - bend_xr))
            # Gentle lush rolling bank rising slightly behind boat & dock
            crest_y = int(round(50.0 - 5.5 * math.sin(t_in * math.pi * 0.85) - 1.5 * math.sin(t_in * math.pi * 2.2)))
            if y < crest_y:
                continue
            depth = y - crest_y
            if x <= bend_xr + 1:
                col = "moss_shadow"
            elif depth == 0:
                col = "sprout_tip" if (x % 3 != 0) else "sage_leaf"
            elif depth <= 2:
                col = "sage_leaf" if ((x + y) % 4 != 0) else "pine_base"
            elif depth <= 5:
                col = "pine_base" if ((x + y) % 3 != 0) else "moss_shadow"
            else:
                col = "moss_shadow"
            art.put(x, y, col)

    # 4. Cozy mossy river stones nestled along both banks & gorge shoreline
    stones = [
        # Left gorge bank stones
        (16, 53, 5.2, 3.0),
        (27, 52, 4.4, 2.6),
        # Center-right shoreline boulders under the craggy cliffs
        (92, 52, 4.8, 2.8),
        (104, 51, 5.4, 3.0),
        (119, 51, 5.5, 3.2),
        (134, 49, 5.8, 3.4),
        (149, 49, 5.5, 3.2),
        (164, 50, 5.6, 3.4),
    ]
    for cx, cy, rx, ry in stones:
        art.ellipse(cx, cy, rx, ry, "muted_stone")
        art.ellipse(cx + 1, cy + 1, rx - 0.8, ry - 0.6, "deep_slate")
        art.ellipse(cx - 1.2, cy - 1.0, rx * 0.55, ry * 0.5, "muted_stone")
        art.put(int(cx - rx * 0.4), int(cy - ry * 0.45), "parchment_mid")
        for mx in range(int(cx - rx * 0.55), int(cx + rx * 0.45)):
            my = int(cy - ry * 0.65)
            art.put(mx, my, "sage_leaf")
            if mx % 2 == 0:
                art.put(mx, my - 1, "sprout_tip")
            art.put(mx, my + 1, "pine_base")

    # 5. Crisp 1px Ink Plum outline around entire riverbank silhouette
    art.outline("ink_plum")

    # Keep the bottom edge of the distant river bend seamless into water at y=55
    bend_xl, bend_xr = _river_bend_bounds(55)
    for x in range(bend_xl, bend_xr + 1):
        art.put(x, 55, "river_mid")

    return art


# =============================================================================
# D2. ANIMATED RIVER WATER (180x32 px, 4 frames -> 720x32 px)
# Anchored at (0, 54) -> spans y=54..85 in 180x90 diorama.
# NO rectangular box walls! Organically masked to left/right mossy riverbanks,
# seamlessly open at top to the off-center winding river gorge, flat grounded base.
# =============================================================================

def _water_x_bounds(y: int) -> tuple[int, int]:
    """Organic curved shoreline bounds for water strip (y in 0..31 -> screen y=54..85)."""
    t = y / 31.0
    xl = int(round(15.0 - 8.5 * (t ** 0.75) - 1.0 * math.sin(t * math.pi)))
    xr = int(round(164.0 + 8.0 * (t ** 0.8) + 1.0 * math.sin(t * math.pi)))
    return xl, xr


def _blit_frame_to_canvas(
    dst: Canvas,
    src: Canvas,
    frame_w: int,
    frame_h: int,
    ox: int,
    oy: int,
) -> None:
    """Blit frame 0 (0..frame_w, 0..frame_h) of `src` onto `dst` at `(ox, oy)`."""
    for sy in range(frame_h):
        dy = oy + sy
        if dy < 0 or dy >= dst.h:
            continue
        for sx in range(frame_w):
            dx = ox + sx
            if dx < 0 or dx >= dst.w:
                continue
            p = src.get(sx, sy)
            if p[3] == 255:
                dst.put(dx, dy, p)


def _build_upper_reflection_sources() -> Tuple[Canvas, Canvas]:
    """Composite upper diorama layers in-memory for physically accurate mirror reflections.

    Returns `(mtn_canvas, fol_canvas)` at 180x90 matching `src/renderer/scene.rs` placements.
    """
    from art_foliage import (
        make_scenery_bamboo,
        make_scenery_bush_lush,
        make_scenery_reeds,
        make_scenery_tree_cozy,
        make_scenery_tree_pine,
    )

    mtn = Canvas(180, 90)
    _blit_frame_to_canvas(mtn, make_scenery_river_mountains(), 180, 44, 0, 14)

    fol = Canvas(180, 90)
    bg = make_scenery_river_bg()
    # Mask out distant river channel water so open sky reflects down through the gorge
    for y in range(45, 56):
        xl, xr = _river_bend_bounds(y)
        for x in range(max(0, xl + 1), min(180, xr)):
            bg.put(x, y, TRANSPARENT)
    _blit_frame_to_canvas(fol, bg, 180, 90, 0, 0)

    pine = make_scenery_tree_pine()
    tree = make_scenery_tree_cozy()
    bush = make_scenery_bush_lush()
    bamboo = make_scenery_bamboo()
    reeds = make_scenery_reeds()

    # Exact placements matching src/renderer/scene.rs Layer 3
    _blit_frame_to_canvas(fol, pine, 28, 44, 14, 11)
    _blit_frame_to_canvas(fol, tree, 32, 40, 1, 17)
    _blit_frame_to_canvas(fol, bush, 24, 16, 18, 41)
    _blit_frame_to_canvas(fol, reeds, 16, 24, 25, 35)

    _blit_frame_to_canvas(fol, bush, 24, 16, 85, 40)
    _blit_frame_to_canvas(fol, reeds, 16, 24, 99, 35)
    _blit_frame_to_canvas(fol, pine, 28, 44, 119, 15)
    _blit_frame_to_canvas(fol, bamboo, 24, 44, 135, 14)
    _blit_frame_to_canvas(fol, tree, 32, 40, 146, 19)
    _blit_frame_to_canvas(fol, reeds, 16, 24, 113, 35)
    _blit_frame_to_canvas(fol, bush, 24, 16, 152, 43)

    return mtn, fol


def make_scenery_river_water() -> Canvas:
    """4 frames (720x32 px): Calm glassy mirror-reflection river water (6-tone soft gradient).

    Mirrors the actual upper treeline, reeds, craggy cliffs, and open sky corridor with
    gentle horizontal scanline wobble, soft feathered edges, and tranquil glassy shimmer.
    """
    mtn_canvas, fol_canvas = _build_upper_reflection_sources()

    GREEN_BRIGHT = {C["sprout_tip"][:3], C["sage_leaf"][:3]}
    GREEN_DARK = {C["pine_base"][:3], C["moss_shadow"][:3]}
    WOOD_TONES = {C["bark_dark"][:3], C["cedar_base"][:3], C["oak_warm"][:3]}
    FLOWER_TONES = {C["soft_berry"][:3], C["coral_fish"][:3], C["amber_gold"][:3]}
    MTN_LIT = {C["parchment_mid"][:3], C["muted_stone"][:3], C["cream_paper"][:3]}
    OPEN_WATER_RGB = {
        C["river_shallow"][:3],
        C["water_foam"][:3],
        C["river_mid"][:3],
        C["cream_paper"][:3],
        C["honey_glow"][:3],
    }

    frames: List[Canvas] = []

    for f in range(4):
        c = Canvas(180, 32)
        phase = (f / 4.0) * 2.0 * math.pi

        for y in range(32):
            xl, xr = _water_x_bounds(y)

            amp = 0.45 + 1.45 * (y / 31.0)
            wave_dx = int(round(amp * math.sin(y * 0.65 + phase)))
            micro_dx = int(round(0.60 * math.cos(y * 1.30 - phase)))
            src_y = int(round(53.0 - y * 1.12))

            fol_row = [False] * 180
            mtn_row = [False] * 180
            fol_rgb_row: List[Tuple[int, int, int]] = [(0, 0, 0)] * 180
            mtn_rgb_row: List[Tuple[int, int, int]] = [(0, 0, 0)] * 180

            for x in range(xl, xr + 1):
                sx_fol = max(0, min(179, x + wave_dx + (micro_dx if y > 4 else 0)))
                sx_mtn = max(0, min(179, x + wave_dx))
                fp = fol_canvas.get(sx_fol, src_y) if 0 <= src_y < 90 else TRANSPARENT
                mp = mtn_canvas.get(sx_mtn, src_y) if 0 <= src_y < 90 else TRANSPARENT
                in_far_bank = (x < 22 + wave_dx and y >= 18) or (x > 121 + wave_dx and y >= 14)
                if fp[3] == 255 or in_far_bank:
                    fol_row[x] = True
                    fol_rgb_row[x] = fp[:3] if fp[3] == 255 else C["river_deep"][:3]
                elif mp[3] == 255:
                    mtn_row[x] = True
                    mtn_rgb_row[x] = mp[:3]

            # Horizontal distance from nearest dark foliage flank for smooth multi-px feathering
            dist_from_fol = [99] * 180
            for x in range(xl, xr + 1):
                if fol_row[x]:
                    dist_from_fol[x] = 0
                elif x > xl:
                    dist_from_fol[x] = min(dist_from_fol[x], dist_from_fol[x - 1] + 1)
            for x in range(xr, xl - 1, -1):
                if not fol_row[x] and x < xr:
                    dist_from_fol[x] = min(dist_from_fol[x], dist_from_fol[x + 1] + 1)

            axis_x = 50.0 + 7.5 * (y / 31.0) + 1.4 * math.sin(y * 0.55 + phase)

            for x in range(xl, xr + 1):
                if y == 0:
                    if 27 <= x <= 97:
                        if 41 <= x <= 61:
                            col = "cream_paper"
                        elif 35 <= x <= 71:
                            col = "water_foam"
                        else:
                            col = "river_shallow"
                    else:
                        col = "ink_plum"
                    c.put(x, y, col)
                    continue

                # 1. Dark glassy inverted reflections of left/right forests, banks & reeds
                if fol_row[x]:
                    rgb = fol_rgb_row[x]
                    if y <= 4 and rgb != C["river_deep"][:3]:
                        stalk_x = (x + (1 if (y >= 3 and (f % 2 == 1)) else 0)) % 3
                        if rgb in FLOWER_TONES and y <= 2:
                            col = "coral_fish"
                        elif rgb in GREEN_BRIGHT:
                            col = "pine_base" if (y <= 2 or stalk_x != 0) else "moss_shadow"
                        elif rgb in GREEN_DARK:
                            col = "moss_shadow" if (y <= 3 or stalk_x == 1) else "river_deep"
                        elif rgb in WOOD_TONES:
                            col = "moss_shadow" if y <= 2 else "deep_slate"
                        else:
                            col = "river_deep"
                    elif y <= 9:
                        if rgb in GREEN_BRIGHT and y == 5 and (x % 3 == 0):
                            col = "moss_shadow"
                        elif rgb in WOOD_TONES:
                            col = "deep_slate"
                        else:
                            col = "river_deep"
                    else:
                        if rgb in WOOD_TONES:
                            col = "deep_slate"
                        elif y >= 22 and ((y + (f // 2)) % 4 == 0):
                            col = "deep_slate"
                        elif y >= 15 and ((y + f) % 6 == 0) and (x < 34 or x > 118):
                            col = "deep_slate"
                        else:
                            col = "river_deep"

                    if y >= 5:
                        near_open = (x > xl and not fol_row[x - 1]) or (x < xr and not fol_row[x + 1])
                        near_open_2 = (x > xl + 1 and not fol_row[x - 2]) or (x < xr - 1 and not fol_row[x + 2])
                        if near_open:
                            col = "river_mid" if ((y + f) % 3 != 0) else "denim_cozy"
                        elif near_open_2 and ((y + f) % 2 == 0):
                            col = "denim_cozy"

                # 2. Silky mid-blue inverted reflection of the craggy rocky mountain
                elif mtn_row[x]:
                    rgb = mtn_rgb_row[x]
                    if rgb in MTN_LIT:
                        col = "river_mid"
                    elif y <= 14:
                        col = "denim_cozy" if (y % 4 != 0) else "river_mid"
                    else:
                        col = "river_mid"

                # 3. Luminous 6-tone soft sky reflection corridor
                else:
                    d_flank = dist_from_fol[x]
                    d_axis = abs(x - axis_x)
                    row_ripple = math.sin(y * 0.92 + phase) * 2.4 + math.cos(y * 1.75 - phase) * 1.2

                    feather_w = 2.0 + 1.8 * (y / 31.0) + (1.2 if (y + f) % 3 == 0 else -0.4)
                    if d_flank <= feather_w and y >= 5:
                        col = "river_mid"
                    elif y <= 3:
                        if d_axis <= 7.0 + row_ripple * 0.4:
                            col = "honey_glow" if (y == 1 and d_axis <= 4.5) else "cream_paper"
                        elif d_axis <= 16.0 + row_ripple:
                            col = "water_foam"
                        else:
                            col = "river_shallow"
                    elif y <= 8:
                        mist_hw = 15.5 - (y - 3) * 0.9 + row_ripple
                        core_hw = 7.5 - (y - 3) * 0.7 + row_ripple * 0.5
                        if d_axis <= core_hw and (y % 2 == 0):
                            col = "cream_paper"
                        elif d_axis <= mist_hw:
                            col = "water_foam"
                        else:
                            col = "river_shallow"
                    elif y <= 23:
                        pillow_hw = 12.5 - (y - 8) * 0.25 + row_ripple * 1.25
                        if d_axis <= pillow_hw and ((y + (f // 2)) % 3 != 1):
                            col = "water_foam"
                        elif d_flank <= feather_w + 3.0 and ((y + f) % 4 == 0):
                            col = "river_mid"
                        else:
                            col = "river_shallow"
                    else:
                        fg_mist_hw = 9.5 - (y - 23) * 0.65 + row_ripple * 1.1
                        if d_axis <= fg_mist_hw and (y % 2 == 0):
                            col = "water_foam"
                        elif (d_flank <= feather_w + 5.5 and y >= 26) or (y >= 29 and d_axis > 14.0):
                            col = "river_mid"
                        else:
                            col = "river_shallow"

                c.put(x, y, col)

        # 4. Soft-feathered glassy specular ribbons (cream_paper core cradled by water_foam halo)
        soft_ribbons = [
            (2,  50, 14, 8,  True,  0.0),
            (4,  51, 16, 9,  True,  0.8),
            (6,  52, 13, 6,  False, 1.5),
            (9,  53, 15, 7,  False, 2.3),
            (12, 54, 12, 5,  False, 0.4),
            (15, 55, 14, 6,  False, 1.2),
            (18, 56, 15, 7,  False, 2.1),
            (21, 56, 12, 5,  False, 2.9),
            (24, 57, 11, 4,  False, 0.7),
            (27, 56, 9,  3,  False, 1.8),
            (29, 57, 7,  0,  False, 2.6),
        ]
        for (ry, cx, foam_hw, cream_hw, warm_core, poff) in soft_ribbons:
            xl, xr = _water_x_bounds(ry)
            wob = int(round(1.9 * math.sin(phase + poff)))
            center = cx + wob
            for xx in range(max(xl + 2, center - foam_hw), min(xr - 2, center + foam_hw) + 1):
                if c.get(xx, ry)[:3] in OPEN_WATER_RGB:
                    dist = abs(xx - center)
                    if dist >= foam_hw - 2 and ((xx + f + ry) % 3 == 0):
                        continue
                    c.put(xx, ry, "water_foam")
            if cream_hw > 0:
                for xx in range(max(xl + 2, center - cream_hw), min(xr - 2, center + cream_hw) + 1):
                    if c.get(xx, ry)[:3] in OPEN_WATER_RGB:
                        dist = abs(xx - center)
                        if warm_core and dist <= 2:
                            c.put(xx, ry, "honey_glow")
                        else:
                            c.put(xx, ry, "cream_paper")

        # 4b. Soft horizontal calm-water weave streaks hugging outer edges of sky corridor
        for (ry, rx, rlen, rcol, poff) in [
            (7,  33, 6, "river_mid", 0.5),
            (11, 69, 8, "river_mid", 1.3),
            (14, 34, 7, "river_mid", 2.1),
            (17, 72, 9, "river_mid", 0.9),
            (20, 32, 8, "river_mid", 1.8),
            (23, 70, 8, "river_mid", 2.6),
            (26, 36, 7, "river_mid", 0.3),
            (28, 68, 9, "river_mid", 1.5),
        ]:
            xl, xr = _water_x_bounds(ry)
            wob = int(round(1.5 * math.sin(phase + poff)))
            for dx in range(rlen):
                xx = rx + dx + wob
                if xl + 2 <= xx <= xr - 2 and c.get(xx, ry)[:3] == C["river_shallow"][:3]:
                    c.put(xx, ry, rcol)

        # 5. Calm shadow beneath wooden dock & dark reflections of dock pilings
        for y in range(11, 14):
            _, xr = _water_x_bounds(y)
            for x in range(118, min(168, xr - 1)):
                c.put(x, y, "deep_slate" if y == 11 else "river_deep")
        for px in (122, 141, 158):
            for y in range(15, 30):
                _, xr = _water_x_bounds(y)
                dx = 1 if ((y + f) % 5 == 0) else 0
                for off in (0, 1, 2):
                    xx = px + off + dx
                    if xx < xr - 1 and (y % 4 != 0):
                        c.put(xx, y, "deep_slate")

        # 6. Quiet horizontal still-water glints inside dark shadowed flanks
        for (ry, rx, rlen, rcol) in [
            (11, 10, 6, "denim_cozy"),
            (19, 12, 5, "river_mid"),
            (26, 8,  4, "denim_cozy"),
            (17, 129, 6, "denim_cozy"),
            (24, 146, 5, "river_mid"),
        ]:
            xl, xr = _water_x_bounds(ry)
            sh = 1 if (f in (1, 2)) else 0
            for dx in range(rlen):
                xx = rx + dx + sh
                if xl + 2 <= xx <= xr - 2:
                    c.put(xx, ry, rcol)

        # 7. Crisp organic Ink Plum boundary & flat grounded bottom edge
        xl_bot, xr_bot = _water_x_bounds(31)
        c.hline(xl_bot, 31, xr_bot - xl_bot + 1, "ink_plum")
        for y in range(1, 31):
            xl, xr = _water_x_bounds(y)
            c.put(xl, y, "ink_plum")
            c.put(xr, y, "ink_plum")

        frames.append(c)

    return assemble_strip(frames)


# =============================================================================
# D3. WOODEN DOCK (64x48 px, 1 frame)
# Anchored at (114, 38) -> spans x=114..177, y=38..85 in 180x90 diorama.
# Far-right end rounds off organically inside x_local<=60 (x_screen<=174) —
# ZERO flat vertical crop at x=179!
# Lantern sits at (152, 28) -> x_local=38..53 (center=45.5), bottom at y_local=5.
# =============================================================================

def make_scenery_river_dock() -> Canvas:
    """64x48 px: Rustic wooden fishing dock with fully rounded mossy stone abutment."""
    art = Canvas(64, 48)

    # 1. Three vertical wooden support pilings standing in the river (y=26..44)
    piling_xs = [8, 27, 44]
    for px in piling_xs:
        for y in range(26, 45):
            if y >= 41:
                art.put(px, y, "cedar_base")
                art.put(px + 1, y, "bark_dark")
                art.put(px + 2, y, "bark_dark")
                art.put(px + 3, y, "river_deep")
            else:
                art.put(px, y, "oak_warm")
                art.put(px + 1, y, "cedar_base")
                art.put(px + 2, y, "cedar_base")
                art.put(px + 3, y, "bark_dark")
        if px != piling_xs[-1]:
            span = (27 - (8 + 4)) if px == 8 else (44 - (27 + 4))
            art.hline(px + 4, 30, span, "cedar_base")
            art.hline(px + 4, 31, span, "bark_dark")

    # 2. Tall sturdy Lantern Post (x_local=44..47, centered cleanly under lantern)
    for y in range(6, 22):
        art.put(44, y, "oak_warm")
        art.put(45, y, "cedar_base")
        art.put(46, y, "cedar_base")
        art.put(47, y, "bark_dark")
    art.rect(42, 5, 8, 2, "oak_warm")
    art.hline(43, 5, 6, "sand_highlight")
    art.hline(42, 7, 8, "bark_dark")
    art.put(43, 8, "cedar_base")
    art.put(48, 8, "bark_dark")

    # 3. Short Mooring Bollard Post on left end of dock (x=8..11, y=14..21)
    for y in range(15, 22):
        art.put(8, y, "oak_warm")
        art.put(9, y, "cedar_base")
        art.put(10, y, "cedar_base")
        art.put(11, y, "bark_dark")
    art.hline(8, 14, 4, "sand_highlight")
    art.hline(7, 17, 6, "parchment_mid")
    art.hline(7, 18, 6, "sand_highlight")
    art.hline(8, 19, 4, "oak_warm")

    # 4. Main Horizontal Wooden Plank Deck (x=4..58, ending cleanly into rounded boulders)
    for x in range(4, 59):
        is_gap = (x - 4) % 6 == 0
        for y in range(20, 24):
            if is_gap:
                col = "bark_dark"
            elif y == 20:
                col = "sand_highlight" if (x % 6 != 5) else "oak_warm"
            elif y in (21, 22):
                col = "oak_warm"
            else:
                col = "cedar_base"
            art.put(x, y, col)
    art.hline(4, 24, 55, "cedar_base")
    art.hline(4, 25, 55, "cedar_base")
    art.hline(4, 26, 55, "bark_dark")
    art.hline(4, 27, 55, "bark_dark")
    for nx in (9, 28, 45, 54):
        art.put(nx, 25, "deep_slate")

    # 5. Cozy tiny wooden bait crate resting on right side of dock (x=50..57, y=15..20)
    art.rect(50, 15, 8, 6, "cedar_base")
    art.hline(50, 15, 8, "sand_highlight")
    art.hline(50, 16, 8, "oak_warm")
    art.vline(50, 15, 6, "oak_warm")
    art.vline(57, 15, 6, "bark_dark")
    art.hline(51, 18, 6, "bark_dark")
    art.hline(50, 20, 8, "bark_dark")

    # 6. Fully rounded mossy stone abutment on far-right (x_local=51..61, NEVER cropped!)
    #    Natural organic rock terrace anchoring dock & grounding right corner cleanly at y=46
    boulders = [
        (56.5, 31.5, 5.2, 4.4),
        (55.0, 39.5, 6.2, 5.0),
        (58.5, 42.5, 4.2, 3.5),
    ]
    for cx, cy, rx, ry in boulders:
        art.ellipse(cx, cy, rx, ry, "muted_stone")
        art.ellipse(cx + 1.0, cy + 1.0, rx - 0.8, ry - 0.8, "deep_slate")
        art.ellipse(cx - 1.2, cy - 1.2, rx * 0.5, ry * 0.45, "muted_stone")
        art.put(int(cx - 2), int(cy - 2), "parchment_mid")

    # Moss caps hugging rounded boulders
    for mx in range(52, 61):
        my = 27 if 54 <= mx <= 58 else 28
        art.put(mx, my, "sage_leaf")
        if mx in (54, 56, 58):
            art.put(mx, my - 1, "sprout_tip")
        art.put(mx, my + 1, "pine_base")
    for mx in range(58, 62):
        art.put(mx, 39, "sage_leaf")
        art.put(mx, 40, "pine_base")

    # Flat grounded stone base at y=45..46 so right corner sits solidly on bottom bar
    for x in range(50, 62):
        if art.get(x, 44)[3] == 255:
            art.put(x, 45, "deep_slate")

    # 7. Crisp 1px Ink Plum outline around entire dock + rounded boulders
    art.outline("ink_plum")

    # 8. Delicate Water Foam waterline wrap hugging piling bases & stone edge
    for px in piling_xs:
        art.hline(px - 1, 45, 6, "water_foam")
        art.put(px - 2, 45, "river_shallow")
        art.put(px + 5, 45, "river_shallow")
    art.hline(48, 45, 4, "water_foam")
    art.put(47, 45, "river_shallow")

    return art
