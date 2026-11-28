"""Pixel-art generator for Codock's Global Archipelago World Map (340x99, strict Cozy Riverbank 24)."""

from __future__ import annotations
import math
from palette import Canvas


def _fbm_noise(x: float, y: float) -> float:
    n1 = math.sin(x * 0.085 + y * 0.062) * math.cos(x * 0.051 - y * 0.093)
    n2 = 0.55 * math.sin(x * 0.19 - y * 0.14 + 1.3) * math.cos(x * 0.16 + y * 0.21)
    n3 = 0.28 * math.sin(x * 0.38 + y * 0.31 + 2.7)
    n4 = 0.14 * math.cos(x * 0.71 - y * 0.63)
    return n1 + n2 + n3 + n4


def _eval_blobs(
    x: float,
    y: float,
    blobs: list[tuple[float, float, float, float, float]],
    carves: list[tuple[float, float, float, float, float]] | None = None,
) -> float:
    val = 0.0
    for cx, cy, rx, ry, w in blobs:
        dx = (x - cx) / rx
        dy = (y - cy) / ry
        d2 = dx * dx + dy * dy
        if d2 < 3.2:
            val += w * math.exp(-d2 * 1.35)
    if carves:
        for cx, cy, rx, ry, w in carves:
            dx = (x - cx) / rx
            dy = (y - cy) / ry
            d2 = dx * dx + dy * dy
            if d2 < 3.0:
                val -= w * math.exp(-d2 * 1.65)
    return val + 0.10 * _fbm_noise(x, y)


def _draw_carved_peak(
    cv: Canvas,
    cx: int,
    base_y: int,
    w: int,
    h: int,
    style: str = "snow",
    seed: int = 0,
) -> None:
    """Hand-carved cartography peak: crisp warm-ink shadow ridges + luminous sunlit flank."""
    if style == "snow":
        ink, sh_mid = "bark_dark", "cedar_base"
        lit_hi, lit_mid, lit_foot = "cream_paper", "water_foam", "river_shallow"
    elif style == "karst":
        ink, sh_mid = "bark_dark", "moss_shadow"
        lit_hi, lit_mid, lit_foot = "water_foam", "sprout_tip", "sage_leaf"
    else:
        ink, sh_mid = "bark_dark", "terracotta"
        lit_hi, lit_mid, lit_foot = "cream_paper", "coral_fish", "sand_highlight"

    for row in range(h):
        t = row / max(1, h - 1)
        yy = base_y - h + 1 + row
        jagged_l = int(round(math.sin(t * 7.0 + seed) * 1.1))
        jagged_r = int(round(math.cos(t * 6.5 + seed * 1.7) * 1.2))
        left_w = int(round((0.10 + 0.92 * (t ** 0.85)) * (w * 0.46))) + (jagged_l if row > 2 else 0)
        right_w = int(round((0.10 + 0.98 * (t ** 0.78)) * (w * 0.56))) + (jagged_r if row > 2 else 0)
        spine = int(round(math.sin(t * 4.2 + seed * 0.9) * (w * 0.09) - t * (w * 0.06)))

        for dx in range(-left_w, right_w + 1):
            xx = cx + dx
            if row >= h - 2 and ((xx + seed) % 3 == 0):
                continue
            if row == 0:
                col = ink
            elif dx == -left_w:
                col = ink if row < h - 1 else sh_mid
            elif dx == right_w:
                col = ink if row < h - 2 else lit_foot
            elif dx <= spine:
                dist_from_spine = spine - dx
                spur_pos = int(round((row * 0.55) + math.sin(seed + row * 0.4)))
                if dist_from_spine <= max(1, int(left_w * 0.48)) or abs(dx + spur_pos) <= 1:
                    col = ink
                elif row > int(h * 0.62):
                    col = sh_mid
                else:
                    col = sh_mid if (dx + row) % 3 != 0 else ink
            else:
                rel = (dx - spine) / max(1, right_w - spine)
                if row < int(h * 0.48) and rel < 0.65:
                    col = lit_hi
                elif row < int(h * 0.76):
                    col = lit_mid if rel < 0.75 else lit_foot
                else:
                    col = lit_foot
                if row > 3 and row < h - 2 and dx == spine + max(2, int((right_w - spine) * 0.52)):
                    col = ink if (row + seed) % 2 == 0 else lit_foot
            cv.put(xx, yy, col)


def _draw_mountain_chain(cv: Canvas, peaks: list[tuple[int, int, int, int, str]]) -> None:
    for idx, (cx, by, w, h, style) in enumerate(sorted(peaks, key=lambda p: p[1])):
        _draw_carved_peak(cv, cx, by, w, h, style=style, seed=idx * 3 + 1)


def _draw_forest_canopy_blob(cv: Canvas, puffs: list[tuple[int, int, int]], autumn: bool = False) -> None:
    hi = "amber_gold" if autumn else "sprout_tip"
    mid = "coral_fish" if autumn else "sage_leaf"
    lo = "terracotta" if autumn else "pine_base"
    sh = "cedar_base" if autumn else "moss_shadow"

    mask = [[False] * cv.w for _ in range(cv.h)]
    for cx, cy, r in puffs:
        for yy in range(max(0, cy - r), min(cv.h, cy + r + 1)):
            for xx in range(max(0, cx - r), min(cv.w, cx + r + 1)):
                dx = xx - cx
                dy = (yy - cy) * 1.15
                if dx * dx + dy * dy <= r * r:
                    mask[yy][xx] = True

    for y in range(cv.h):
        for x in range(cv.w):
            if not mask[y][x]:
                continue
            top1 = (y == 0) or not mask[y - 1][x]
            bot1 = (y == cv.h - 1) or not mask[y + 1][x]
            bot2 = (y >= cv.h - 2) or not mask[y + 2][x]
            if bot1:
                col = sh
            elif bot2:
                col = lo
            elif top1:
                col = hi
            else:
                col = hi if ((x * 3 + y * 5) % 11 == 0) else mid
            cv.put(x, y, col)
            if bot1 and x % 4 == 0 and y + 1 < cv.h:
                cv.put(x, y + 1, "bark_dark")


def _draw_accent_pine(cv: Canvas, cx: int, y: int) -> None:
    cv.put(cx, y, "bark_dark")
    cv.put(cx, y - 3, "sprout_tip")
    cv.put(cx - 1, y - 2, "sage_leaf")
    cv.put(cx, y - 2, "pine_base")
    cv.put(cx + 1, y - 2, "pine_base")
    cv.put(cx - 1, y - 1, "pine_base")
    cv.put(cx, y - 1, "moss_shadow")
    cv.put(cx + 1, y - 1, "moss_shadow")


def _draw_bamboo_clump(cv: Canvas, x: int, y: int) -> None:
    for dy in range(4):
        cv.put(x, y - dy, "sprout_tip" if dy % 2 == 0 else "pine_base")
    for dy in range(3):
        cv.put(x + 2, y - dy, "sage_leaf" if dy % 2 == 1 else "pine_base")
    cv.put(x - 1, y - 3, "sprout_tip")
    cv.put(x + 1, y - 4, "sprout_tip")
    cv.put(x + 3, y - 3, "sage_leaf")


def _draw_palm_mini(cv: Canvas, bx: int, by: int, flip: int = 1) -> None:
    cv.put(bx, by, "bark_dark")
    cv.put(bx, by - 1, "cedar_base")
    cv.put(bx + flip, by - 2, "oak_warm")
    cv.put(bx + flip, by - 3, "cedar_base")
    tx, ty = bx + flip, by - 4
    for dx, dy in [(-2, 0), (-1, -1), (0, -1), (1, -1), (2, 0), (0, 0), (-1, 0), (1, 0)]:
        cv.put(tx + dx, ty + dy, "sprout_tip" if dy < 0 else ("sage_leaf" if dx <= 0 else "pine_base"))


def _draw_carved_cliff(cv: Canvas, pts: list[tuple[int, int]], height: int = 2, stone: bool = False) -> None:
    full: list[tuple[int, int]] = []
    for i in range(len(pts) - 1):
        x0, y0 = pts[i]
        x1, y1 = pts[i + 1]
        steps = max(abs(x1 - x0), abs(y1 - y0), 1)
        for s in range(steps + 1):
            px = int(round(x0 + (x1 - x0) * s / steps))
            py = int(round(y0 + (y1 - y0) * s / steps))
            if not full or full[-1] != (px, py):
                full.append((px, py))

    face_hi = "sand_highlight" if not stone else "muted_stone"
    face_mid = "oak_warm" if not stone else "denim_cozy"
    crease = "bark_dark"

    for idx, (x, y) in enumerate(full):
        cv.put(x, y - 1, "sprout_tip")
        for dy in range(height):
            if dy == height - 1:
                col = crease if idx % 3 != 0 else face_mid
            else:
                col = face_hi if (x % 3 != 0) else face_mid
            cv.put(x, y + dy, col)
        cv.put(x, y + height, "pine_base")


def _draw_village(cv: Canvas, x: int, y: int) -> None:
    cv.rect(x - 1, y - 3, 6, 4, "bark_dark")
    cv.rect(x, y - 2, 4, 2, "cream_paper")
    cv.put(x + 1, y - 1, "amber_gold")
    for dx in range(-1, 5):
        cv.put(x + dx, y - 3, "terracotta")
    for dx in range(0, 4):
        cv.put(x + dx, y - 4, "coral_fish")
    cv.put(x + 3, y - 5, "cream_paper")
    cv.put(x + 4, y - 6, "water_foam")

    hx, hy = x + 6, y + 2
    cv.rect(hx - 1, hy - 2, 5, 3, "bark_dark")
    cv.rect(hx, hy - 1, 3, 1, "parchment_mid")
    for dx in range(-1, 4):
        cv.put(hx + dx, hy - 2, "oak_warm")
    for dx in range(0, 3):
        cv.put(hx + dx, hy - 3, "coral_fish")


def _draw_watermill(cv: Canvas, x: int, y: int) -> None:
    cv.rect(x - 1, y - 3, 5, 4, "bark_dark")
    cv.rect(x, y - 2, 3, 2, "parchment_mid")
    for dx in range(-1, 4):
        cv.put(x + dx, y - 3, "oak_warm")
    for dx in range(0, 3):
        cv.put(x + dx, y - 4, "sand_highlight")
    cv.put(x + 4, y - 1, "water_foam")
    cv.put(x + 4, y, "oak_warm")


def _draw_camp(cv: Canvas, x: int, y: int) -> None:
    cv.put(x, y - 2, "cream_paper")
    cv.put(x - 1, y - 1, "cream_paper")
    cv.put(x, y - 1, "sand_highlight")
    cv.put(x + 1, y - 1, "parchment_mid")
    cv.put(x - 1, y, "bark_dark")
    cv.put(x + 1, y, "bark_dark")
    cv.put(x + 3, y, "coral_fish")
    cv.put(x + 3, y - 1, "honey_glow")


def _draw_pagoda(cv: Canvas, cx: int, base_y: int) -> None:
    for dx in range(-3, 4):
        cv.put(cx + dx, base_y, "bark_dark")
    cv.rect(cx - 2, base_y - 2, 5, 2, "cream_paper")
    cv.put(cx, base_y - 1, "amber_gold")
    for dx in range(-3, 4):
        cv.put(cx + dx, base_y - 3, "terracotta")
    cv.rect(cx - 1, base_y - 4, 3, 1, "cream_paper")
    for dx in range(-2, 3):
        cv.put(cx + dx, base_y - 5, "coral_fish" if dx <= 0 else "terracotta")
    cv.put(cx, base_y - 6, "amber_gold")


def _draw_lighthouse(cv: Canvas, cx: int, base_y: int) -> None:
    for dy in range(1, 7):
        col = "coral_fish" if dy % 2 == 0 else "cream_paper"
        cv.put(cx - 1, base_y - dy, "bark_dark")
        cv.put(cx, base_y - dy, col)
        cv.put(cx + 1, base_y - dy, "bark_dark")
    cv.put(cx, base_y - 7, "honey_glow")
    cv.put(cx - 1, base_y - 7, "amber_gold")
    cv.put(cx + 1, base_y - 7, "amber_gold")
    cv.put(cx, base_y - 8, "terracotta")


def _draw_pier(cv: Canvas, x: int, y: int) -> None:
    for dx in range(6):
        cv.put(x + dx, y, "sand_highlight")
        cv.put(x + dx, y + 1, "bark_dark")
    cv.rect(x - 2, y - 2, 4, 2, "parchment_mid")
    cv.put(x - 1, y - 1, "amber_gold")
    for dx in range(-3, 3):
        cv.put(x + dx, y - 3, "sand_highlight")
    for dx in range(-2, 2):
        cv.put(x + dx, y - 4, "amber_gold")


def _draw_ruin(cv: Canvas, cx: int, base_y: int) -> None:
    cv.rect(cx - 1, base_y - 5, 3, 6, "bark_dark")
    cv.rect(cx - 1, base_y - 4, 2, 4, "muted_stone")
    cv.put(cx - 1, base_y - 6, "parchment_mid")
    cv.put(cx + 1, base_y - 6, "bark_dark")
    cv.put(cx, base_y - 2, "honey_glow")


def _paint_river_path(
    cv: Canvas,
    elev: list[list[float]],
    land_t: float,
    pts: list[tuple[int, int]],
    width: int = 1,
) -> None:
    h, w = len(elev), len(elev[0])
    for i in range(len(pts) - 1):
        x0, y0 = pts[i]
        x1, y1 = pts[i + 1]
        steps = max(abs(x1 - x0), abs(y1 - y0), 1)
        for s in range(steps + 1):
            rx = int(round(x0 + (x1 - x0) * s / steps))
            ry = int(round(y0 + (y1 - y0) * s / steps))
            for dx in range(-width, width + 1):
                xx = rx + dx
                if 0 <= xx < w and 0 <= ry < h and elev[ry][xx] >= land_t:
                    cv.put(xx, ry, "water_foam" if (dx == 0 and s % 4 == 0) else "river_shallow")


def _paint_inland_pond(
    cv: Canvas,
    elev: list[list[float]],
    land_t: float,
    cx: int,
    cy: int,
    rx: int,
    ry: int,
) -> None:
    h, w = len(elev), len(elev[0])
    for yy in range(cy - ry - 1, cy + ry + 2):
        for xx in range(cx - rx - 1, cx + rx + 2):
            if 0 <= xx < w and 0 <= yy < h and elev[yy][xx] >= land_t:
                d = ((xx - cx) / max(1, rx)) ** 2 + ((yy - cy) / max(1, ry)) ** 2
                if d <= 0.72:
                    cv.put(xx, yy, "river_shallow")
                elif d <= 1.0:
                    cv.put(xx, yy, "water_foam")


def make_scenery_world_map() -> Canvas:
    """Build the 340x99 base archipelago atlas map (strict 24-color palette, hard alpha 255).

    Dynamic layers (volumetric translucent clouds + shadows, animated lighthouse beacon,
    drifting ocean glints, sailing ship, dotted routes, interactive pins, and HUD) are
    composited live in `src/renderer/world_map.rs`.
    """
    W, H = 340, 99
    cv = Canvas(W, H)

    # 1. Calm sunlit ocean + subtle nautical chart lines
    for y in range(H):
        for x in range(W):
            if (x % 44 == 0 or y % 30 == 0) and (x + y) % 5 == 0:
                col = "denim_cozy"
            else:
                col = "river_mid"
            cv.put(x, y, col)

    # 2. Contiguous Main Island (Codock Island) + 2nd Eastern Frontier Island + Satellite Islets
    mainland_blobs = [
        (74, 46, 36, 22, 1.05),
        (54, 58, 22, 15, 0.85),
        (86, 26, 26, 14, 0.90),
        (124, 40, 34, 19, 1.02),
        (114, 62, 26, 15, 0.85),
        (170, 31, 32, 17, 1.04),
        (198, 37, 22, 14, 0.86),
        (156, 20, 22, 12, 0.78),
        (152, 68, 28, 12, 0.92),
        (184, 74, 22, 11, 0.86),
        (134, 76, 18, 10, 0.78),
    ]
    mainland_carves = [
        (98, 72, 16, 11, 0.78),
        (176, 56, 22, 10, 0.98),
        (196, 56, 16, 10, 0.85),
        (128, 14, 18, 9, 0.72),
        (46, 30, 14, 11, 0.65),
    ]
    east_island_blobs = [
        (304, 44, 38, 28, 1.06),
        (274, 36, 22, 16, 0.88),
        (280, 66, 24, 16, 0.90),
        (322, 76, 26, 16, 0.92),
        (318, 16, 24, 14, 0.88),
    ]
    east_carves = [(264, 52, 14, 11, 0.75)]
    satellite_islets = [
        ("sw_cape", [(33, 66, 10, 7, 0.88)]),
        ("reef_cay_1", [(204, 83, 10, 6, 0.86)]),
        ("reef_cay_2", [(222, 74, 8, 5, 0.84)]),
        ("reef_cay_3", [(118, 88, 9, 5, 0.82)]),
        ("north_islet", [(130, 11, 9, 5, 0.84)]),
        ("strait_islet", [(236, 46, 9, 6, 0.85)]),
        ("west_tip", [(4, 34, 11, 14, 0.88)]),
    ]

    LAND_T = 0.62
    elev = [[0.0] * W for _ in range(H)]
    region = [[""] * W for _ in range(H)]

    for y in range(H):
        for x in range(W):
            v_main = _eval_blobs(x, y, mainland_blobs, mainland_carves)
            v_east = _eval_blobs(x, y, east_island_blobs, east_carves)
            best_v, best_r = v_main, "main"
            if v_east > best_v:
                best_v, best_r = v_east, "east"
            for sname, sblobs in satellite_islets:
                sv = _eval_blobs(x, y, sblobs, None)
                if sv > best_v:
                    best_v, best_r = sv, sname
            elev[y][x] = best_v
            region[y][x] = best_r

    # 3. Smooth bathymetry & soft pastel storybook terrain
    for y in range(H):
        for x in range(W):
            v = elev[y][x]
            reg = region[y][x]
            if v < LAND_T:
                in_coral_bay = 146 <= x <= 232 and 50 <= y <= 92
                if v >= 0.45 or (in_coral_bay and v >= 0.34):
                    cv.put(x, y, "river_shallow")
                elif v >= 0.16:
                    cv.put(x, y, "river_mid")
                else:
                    cv.put(x, y, "river_deep")
            else:
                if reg == "main":
                    wob = 5.5 * _fbm_noise(x * 0.65, y * 0.65)
                    coral_dist = math.hypot((x - 168) / 48.0, (y - 74) / 18.0) + wob * 0.03
                    bamboo_dist = math.hypot((x - 178) / 46.0, (y - 28) / 26.0) + wob * 0.03
                    if coral_dist < 1.05:
                        if v < 0.79:
                            col = "parchment_mid" if v < 0.70 else "sand_highlight"
                        elif v < 0.94:
                            col = "sprout_tip"
                        else:
                            col = "sage_leaf"
                    elif bamboo_dist < 1.05:
                        if v < 0.68:
                            col = "parchment_mid"
                        elif v < 0.87:
                            col = "sprout_tip"
                        else:
                            col = "sage_leaf"
                    else:
                        if v < 0.68:
                            col = "parchment_mid"
                        elif v < 0.81:
                            col = "sprout_tip"
                        elif v < 1.08:
                            col = "sage_leaf"
                        else:
                            col = "pine_base"
                elif reg in ("reef_cay_1", "reef_cay_2", "reef_cay_3"):
                    col = "parchment_mid" if v < 0.76 else "sprout_tip"
                elif reg == "sw_cape":
                    col = "parchment_mid" if v < 0.75 else "sage_leaf"
                elif reg in ("north_islet", "strait_islet", "west_tip"):
                    col = "parchment_mid" if v < 0.70 else "sprout_tip"
                else:
                    if v < 0.70:
                        col = "parchment_mid"
                    elif v < 0.86:
                        col = "sand_highlight" if y < 52 else "sage_leaf"
                    elif v < 1.05:
                        col = "sage_leaf"
                    else:
                        col = "pine_base"
                cv.put(x, y, col)

    # 4. Selective warm-ink coastline outline + gentle surf foam
    for y in range(1, H - 1):
        for x in range(1, W - 1):
            if elev[y][x] >= LAND_T:
                if elev[y + 1][x] < LAND_T:
                    cv.put(x, y, "bark_dark")
                    if y + 1 < H:
                        cv.put(x, y + 1, "cedar_base")
                    if y + 2 < H and elev[y + 2][x] < LAND_T:
                        cv.put(x, y + 2, "water_foam")
                elif (
                    elev[y - 1][x] < LAND_T
                    or elev[y][x - 1] < LAND_T
                    or elev[y][x + 1] < LAND_T
                ):
                    cv.put(x, y, "bark_dark")

    # 5. Stepped inland cliffs & escarpments
    _draw_carved_cliff(cv, [(54, 42), (62, 40), (72, 39), (79, 41)], height=2, stone=False)
    _draw_carved_cliff(cv, [(112, 49), (121, 51), (130, 50), (138, 47)], height=2, stone=False)
    _draw_carved_cliff(cv, [(118, 66), (126, 68), (135, 67)], height=2, stone=False)
    _draw_carved_cliff(cv, [(154, 37), (164, 39), (176, 40), (186, 42)], height=2, stone=True)
    _draw_carved_cliff(cv, [(265, 42), (273, 45), (281, 44)], height=2, stone=False)
    _draw_carved_cliff(cv, [(268, 63), (277, 65), (285, 63)], height=2, stone=False)

    # 6. Interconnected river system & highland ponds
    main_river = [
        (88, 22), (86, 28), (85, 34), (89, 40), (95, 45),
        (100, 51), (102, 57), (101, 63), (99, 68),
    ]
    _paint_river_path(cv, elev, LAND_T, main_river, width=1)

    west_creek = [(74, 29), (71, 34), (73, 38), (80, 41), (89, 40)]
    _paint_river_path(cv, elev, LAND_T, west_creek, width=0)
    _paint_inland_pond(cv, elev, LAND_T, 75, 36, 4, 2)

    bamboo_stream = [(158, 32), (149, 36), (138, 38), (127, 41), (115, 43), (103, 45), (95, 45)]
    _paint_river_path(cv, elev, LAND_T, bamboo_stream, width=0)
    _paint_inland_pond(cv, elev, LAND_T, 158, 34, 4, 2)

    coral_brook = [(126, 53), (129, 57), (134, 60), (141, 60), (147, 58)]
    _paint_river_path(cv, elev, LAND_T, coral_brook, width=0)

    east_river = [(290, 34), (285, 41), (281, 47), (275, 51), (268, 52)]
    _paint_river_path(cv, elev, LAND_T, east_river, width=0)
    _paint_inland_pond(cv, elev, LAND_T, 282, 52, 5, 3)

    for dx in range(-2, 3):
        cv.put(95 + dx, 45, "sand_highlight")
        cv.put(95 + dx, 46, "bark_dark")
    for dx in range(-1, 3):
        cv.put(138 + dx, 38, "parchment_mid")
        cv.put(138 + dx, 39, "bark_dark")

    # 7. Painterly scalloped forest canopies
    _draw_forest_canopy_blob(cv, [(54, 49, 5), (60, 46, 4), (52, 56, 5), (58, 59, 5), (64, 59, 4)])
    _draw_forest_canopy_blob(cv, [(79, 58, 4), (84, 58, 4)])
    _draw_forest_canopy_blob(cv, [(108, 37, 4), (114, 36, 5), (121, 35, 5), (128, 35, 5), (135, 33, 4)])
    _draw_forest_canopy_blob(cv, [(110, 56, 5), (116, 58, 5), (122, 60, 4), (113, 62, 4)])
    # Maple Vale Eastern Isle — rich crimson & amber autumn forests!
    _draw_forest_canopy_blob(cv, [(267, 39, 5), (273, 41, 5), (269, 46, 4)], autumn=True)
    _draw_forest_canopy_blob(cv, [(291, 49, 5), (296, 54, 5), (289, 58, 5)], autumn=True)
    _draw_forest_canopy_blob(cv, [(274, 65, 5), (282, 69, 5), (288, 66, 4)], autumn=True)

    # 8. Hand-carved mountain ridge chains
    _draw_mountain_chain(cv, [
        (69, 29, 13, 10, "snow"),
        (80, 27, 17, 14, "snow"),
        (93, 26, 20, 16, "snow"),
        (107, 30, 15, 11, "snow"),
        (86, 31, 13, 9, "snow"),
    ])
    _draw_mountain_chain(cv, [
        (153, 25, 15, 13, "karst"),
        (169, 24, 19, 17, "karst"),
        (186, 27, 17, 15, "karst"),
        (201, 34, 14, 12, "karst"),
        (178, 30, 13, 10, "karst"),
    ])
    _draw_mountain_chain(cv, [
        (140, 68, 9, 6, "crag"),
        (148, 70, 8, 5, "crag"),
    ])
    _draw_mountain_chain(cv, [
        (293, 35, 19, 16, "snow"),
        (313, 39, 21, 18, "karst"),
        (283, 64, 15, 12, "karst"),
    ])

    # Static waterfall base (shimmering highlights animated live in Rust)
    for wy in range(21, 34):
        cv.put(157, wy, "cream_paper" if wy % 2 == 0 else "water_foam")
        cv.put(158, wy, "water_foam" if wy % 2 == 0 else "river_shallow")
        if wy > 24:
            cv.put(161, wy, "water_foam" if wy % 2 == 1 else "river_shallow")

    # 9. Cozy landmarks & coastal details
    _draw_village(cv, 67, 52)
    _draw_watermill(cv, 99, 41)
    _draw_camp(cv, 122, 46)
    for dx in range(5):
        cv.put(94 + dx, 63, "sand_highlight")
        cv.put(94 + dx, 64, "bark_dark")

    _draw_pagoda(cv, 194, 38)
    for bx, by in [(146, 31), (165, 34), (171, 38), (182, 40), (200, 42), (161, 38)]:
        _draw_bamboo_clump(cv, bx, by)

    for rx, ry, col in [
        (164, 57, "peach_skin"), (170, 58, "coral_fish"), (182, 58, "peach_skin"),
        (191, 61, "amber_gold"), (198, 57, "peach_skin"), (196, 78, "coral_fish"),
        (212, 79, "peach_skin"), (211, 68, "coral_fish"), (152, 81, "peach_skin"),
    ]:
        if 0 <= ry < H and 0 <= rx < W and elev[ry][rx] < LAND_T:
            cv.put(rx, ry, col)
            cv.put(rx + 1, ry, "water_foam")

    _draw_pier(cv, 158, 66)
    _draw_palm_mini(cv, 152, 74, flip=1)
    _draw_palm_mini(cv, 168, 70, flip=1)
    _draw_palm_mini(cv, 182, 74, flip=-1)
    _draw_palm_mini(cv, 191, 72, flip=1)
    _draw_palm_mini(cv, 205, 83, flip=1)
    _draw_palm_mini(cv, 222, 74, flip=-1)

    _draw_lighthouse(cv, 33, 66)
    _draw_accent_pine(cv, 130, 12)
    _draw_accent_pine(cv, 236, 47)
    _draw_accent_pine(cv, 118, 88)
    _draw_accent_pine(cv, 5, 35)
    _draw_ruin(cv, 274, 41)
    # Maple Vale autumn lakeside village & alpine bell-spire on Eastern Isle!
    _draw_village(cv, 286, 55)
    cv.rect(294, 45, 3, 5, "bark_dark")
    cv.rect(295, 46, 1, 3, "cream_paper")
    cv.put(295, 44, "denim_cozy")
    cv.put(295, 43, "amber_gold")

    return cv
