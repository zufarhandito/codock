"""Hand-crafted 32x32 chibi fisherman animations (5 files, 4 frames each)."""

from __future__ import annotations
from typing import List, Tuple
from palette import Canvas, assemble_strip


def _draw_angler_body(
    c: Canvas,
    head_dy: int = 0,
    body_dx: int = 0,
    body_dy: int = 0,
    scarf_frame: int = 0,
    expression: str = "normal",  # "normal", "focus", "happy", "cozy"
    arms_mode: str = "hold",     # "hold", "cast_back", "cast_up", "cast_fwd", "reel", "catch_up", "mug"
    mug_steam: int = 0,
) -> None:
    """Draw the chibi seated angler facing LEFT inside a 32x32 frame.

    Body rests on boat bench around y=28..30, horizontally centered around x=17..19.
    """
    bx = 16 + body_dx
    by = 19 + body_dy
    hx = 16 + body_dx
    hy = 9 + head_dy + body_dy

    # --- 1. Fluttering scarf tail behind back (right side) ---
    tail_offsets = [
        [(6, 0), (7, 0), (8, 0), (9, 1), (8, 1)],
        [(6, 0), (7, 0), (8, -1), (9, 0), (10, 0)],
        [(6, 0), (7, 0), (8, 0), (9, 0), (10, 1)],
        [(6, 0), (7, 0), (8, 1), (9, 1), (8, 0)],
    ]
    tail = tail_offsets[scarf_frame % 4]
    for i, (dx, dy) in enumerate(tail):
        col = "coral_fish" if i <= 1 else ("terracotta" if i < 4 else "soft_berry")
        c.put(bx + dx, by + dy, col)

    # --- 2. Seated lower body: denim overalls + legs + little boots ---
    # Torso overalls
    torso = [
        "..TTTTT..",
        ".TDDDDDT.",
        ".TDADDDT.",
        ".DDDDDDD.",
        "DDDDDDDD.",
        "BDDDDDDD.",
    ]
    # Draw overalls torso at (bx - 2, by + 1)
    for dy, row in enumerate(torso):
        for dx, ch in enumerate(row):
            if ch == ".":
                continue
            col = {
                "T": "terracotta",
                "D": "denim_cozy" if dx < 6 else "river_deep",
                "A": "amber_gold",
                "B": "river_deep",
            }[ch]
            c.put(bx - 2 + dx, by + 1 + dy, col)

    # Seated knees extending left + cozy boots
    # Knees at (bx - 5 .. bx - 2, by + 5 .. by + 7)
    c.rect(bx - 5, by + 5, 4, 3, "denim_cozy")
    c.hline(bx - 5, by + 5, 3, "river_shallow")  # soft top knee highlight
    c.hline(bx - 4, by + 7, 4, "river_deep")     # underside shadow
    # Tiny boots tucked down-left
    c.rect(bx - 6, by + 7, 3, 2, "cedar_base")
    c.put(bx - 6, by + 7, "oak_warm")
    c.put(bx - 4, by + 8, "bark_dark")
    # Seated seat underside
    c.hline(bx - 2, by + 7, 7, "river_deep")
    c.hline(bx - 1, by + 8, 6, "bark_dark")

    # --- 3. Cozy Terracotta Scarf around neck ---
    c.hline(bx - 2, by, 9, "terracotta")
    c.hline(bx - 1, by, 3, "coral_fish")
    c.hline(bx - 2, by + 1, 8, "terracotta")
    c.put(bx + 4, by + 1, "soft_berry")
    c.put(bx + 5, by + 1, "soft_berry")
    # Little front scarf knot hanging left
    c.put(bx - 2, by + 2, "coral_fish")
    c.put(bx - 1, by + 2, "terracotta")
    c.put(bx - 2, by + 3, "terracotta")

    # --- 4. Head + Face (facing left, 3/4 chibi view with clean skin margin around both eyes) ---
    head_grid = [
        "..PPPPPP..",
        ".FFFFFFFB.",
        ".FFFFFFFB.",
        ".FFFFFFFB.",
        ".FFFFFFFB.",
        "..FFFFFF..",
    ]
    for dy, row in enumerate(head_grid):
        for dx, ch in enumerate(row):
            if ch == ".":
                continue
            col = {
                "P": "parchment_mid",
                "F": "peach_skin",
                "B": "bark_dark",  # cozy hair peeking right side
            }[ch]
            c.put(hx - 4 + dx, hy + 4 + dy, col)
    # Ear / hair tuft on right cheek
    c.put(hx + 4, hy + 6, "cedar_base")
    c.put(hx + 4, hy + 7, "bark_dark")
    # Subtle warm rosy cheek under left eye
    c.put(hx - 2, hy + 8, "coral_fish")

    # Eyes (facing left: crisp 1px peach margin at hx-3, left eye at hx-2, right eye at hx+1)
    if expression == "normal":
        c.put(hx - 2, hy + 6, "ink_plum")
        c.put(hx - 2, hy + 7, "ink_plum")
        c.put(hx + 1, hy + 6, "ink_plum")
        c.put(hx + 1, hy + 7, "ink_plum")
    elif expression == "focus":
        # Determined tiny eyes + slight brow
        c.put(hx - 2, hy + 6, "ink_plum")
        c.put(hx - 2, hy + 7, "ink_plum")
        c.put(hx + 1, hy + 6, "ink_plum")
        c.put(hx + 1, hy + 7, "ink_plum")
        c.put(hx + 2, hy + 6, "bark_dark")
    elif expression == "happy":
        # Cheerful smiling eyes (^ ^) + warm blush
        c.put(hx - 2, hy + 6, "ink_plum")
        c.put(hx - 1, hy + 7, "ink_plum")
        c.put(hx + 1, hy + 6, "ink_plum")
        c.put(hx + 2, hy + 7, "ink_plum")
        c.put(hx - 3, hy + 8, "coral_fish")
        c.put(hx + 2, hy + 8, "coral_fish")
    elif expression == "cozy":
        # Relaxed closed peaceful eyes (- -)
        c.put(hx - 2, hy + 7, "ink_plum")
        c.put(hx - 1, hy + 7, "ink_plum")
        c.put(hx + 1, hy + 7, "ink_plum")
        c.put(hx + 2, hy + 7, "ink_plum")

    # --- 5. Iconic Cozy Cream Bucket Hat ---
    hat_grid = [
        "...PPPPPP...",
        "..PPPPPPPp..",
        ".PPPPPPPPpp.",
        ".TTTTTTTTTT.",
        "PPPPPPPPPppp",
        ".pppppppppp.",
    ]
    for dy, row in enumerate(hat_grid):
        for dx, ch in enumerate(row):
            if ch == ".":
                continue
            col = {
                "P": "cream_paper",
                "p": "parchment_mid",
                "T": "terracotta" if dx < 8 else "soft_berry",
            }[ch]
            c.put(hx - 5 + dx, hy + dy, col)
    # Extra crisp bucket brim highlight on top-left
    c.put(hx - 5, hy + 4, "cream_paper")
    c.put(hx - 4, hy + 4, "cream_paper")

    # --- 6. Arms & Props (hands/sleeves) ---
    if arms_mode == "hold":
        # Both cozy sleeves reaching slightly left to hold rod
        c.rect(bx - 4, by + 2, 3, 2, "terracotta")
        c.put(bx - 4, by + 2, "coral_fish")
        c.put(bx - 5, by + 2, "peach_skin")
        c.put(bx - 5, by + 3, "peach_skin")
    elif arms_mode == "cast_back":
        # Right arm raised up-back holding rod behind shoulder
        c.rect(bx + 2, by - 1, 2, 3, "terracotta")
        c.put(bx + 3, by - 2, "peach_skin")
        c.put(bx - 3, by + 2, "terracotta")
        c.put(bx - 4, by + 2, "peach_skin")
    elif arms_mode == "cast_up":
        # Arms swinging high forward above hat
        c.rect(bx - 3, by - 1, 2, 3, "terracotta")
        c.put(bx - 3, by - 2, "peach_skin")
        c.put(bx - 2, by - 2, "peach_skin")
    elif arms_mode == "cast_fwd":
        # Arms thrust forward-left
        c.rect(bx - 5, by + 1, 4, 2, "terracotta")
        c.put(bx - 5, by + 1, "coral_fish")
        c.put(bx - 6, by + 1, "peach_skin")
        c.put(bx - 6, by + 2, "peach_skin")
    elif arms_mode == "reel":
        # Leaning back pulling hard on rod handle
        c.rect(bx - 4, by + 1, 3, 2, "terracotta")
        c.put(bx - 5, by + 1, "peach_skin")
        c.put(bx - 4, by + 3, "peach_skin")
    elif arms_mode == "catch_up":
        # Both arms raised cheerfully!
        c.rect(bx - 4, by - 1, 2, 3, "terracotta")
        c.put(bx - 4, by - 2, "peach_skin")
        c.put(bx - 3, by - 2, "peach_skin")
        c.rect(bx + 4, by - 1, 2, 3, "terracotta")
        c.put(bx + 5, by - 2, "peach_skin")
    elif arms_mode == "mug":
        # Holding a tiny warm coffee mug in front!
        c.rect(bx - 3, by + 2, 3, 2, "terracotta")
        c.put(bx - 4, by + 3, "peach_skin")
        # Cute coffee mug at (bx - 7 .. bx - 4, by + 1 .. by + 4)
        c.rect(bx - 7, by + 1, 3, 4, "cream_paper")
        c.hline(bx - 7, by + 2, 3, "terracotta")
        c.put(bx - 5, by + 4, "parchment_mid")
        c.put(bx - 8, by + 2, "parchment_mid")  # tiny mug handle
        c.put(bx - 8, by + 3, "parchment_mid")
        # Dark coffee top rim
        c.put(bx - 6, by + 1, "bark_dark")


def _finalize_char_frame(body_canvas: Canvas, steam_pts: List[Tuple[int, int]] | None = None) -> Canvas:
    """Apply 1px Ink Plum outline to body, then overlay optional crisp coffee steam."""
    out = body_canvas.copy()
    out.outline("ink_plum")
    if steam_pts:
        for i, (sx, sy) in enumerate(steam_pts):
            out.put(sx, sy, "cream_paper" if i % 2 == 0 else "parchment_mid")
    return out


def make_char_angler_idle() -> Canvas:
    """4 frames (128x32): Seated angler (rod separated to assets/sprites/rods/)."""
    frames: List[Canvas] = []
    head_dys = [0, 0, 1, 0]
    for i in range(4):
        c = Canvas(32, 32)
        _draw_angler_body(c, head_dy=head_dys[i], body_dx=0, body_dy=0, scarf_frame=i, expression="normal", arms_mode="hold")
        frames.append(_finalize_char_frame(c))
    return assemble_strip(frames)


def make_char_angler_cast() -> Canvas:
    """4 frames (128x32): Casting pose (rod separated to assets/sprites/rods/)."""
    frames: List[Canvas] = []
    configs = [
        (0, 1, "cast_back"),
        (-1, 0, "cast_up"),
        (0, -1, "cast_fwd"),
        (0, 0, "hold"),
    ]
    for i, (hdy, bdx, arms) in enumerate(configs):
        c = Canvas(32, 32)
        _draw_angler_body(c, head_dy=hdy, body_dx=bdx, body_dy=0, scarf_frame=(i + 1) % 4, expression="focus", arms_mode=arms)
        frames.append(_finalize_char_frame(c))
    return assemble_strip(frames)


def make_char_angler_reel() -> Canvas:
    """4 frames (128x32): Leaning back reeling (rod separated to assets/sprites/rods/)."""
    frames: List[Canvas] = []
    configs = [
        (0, 1),
        (-1, 2),
        (0, 1),
        (0, 2),
    ]
    for i, (hdy, bdx) in enumerate(configs):
        c = Canvas(32, 32)
        _draw_angler_body(c, head_dy=hdy, body_dx=bdx, body_dy=0, scarf_frame=i, expression="focus", arms_mode="reel")
        frames.append(_finalize_char_frame(c))
    return assemble_strip(frames)


def make_char_angler_catch() -> Canvas:
    """4 frames (128x32): Happy celebratory bounce raising hands (rod separated)."""
    frames: List[Canvas] = []
    bounce_dys = [0, -2, -1, 0]
    for i, bdy in enumerate(bounce_dys):
        c = Canvas(32, 32)
        _draw_angler_body(c, head_dy=0, body_dx=0, body_dy=bdy, scarf_frame=i, expression="happy", arms_mode="catch_up")
        frames.append(_finalize_char_frame(c))
    return assemble_strip(frames)


def make_char_angler_break() -> Canvas:
    """4 frames (128x32): Holding warm coffee mug with rising steam (resting rod separated)."""
    frames: List[Canvas] = []
    steam_frames = [
        [(10, 18), (11, 16), (10, 14)],
        [(11, 17), (10, 15), (11, 13)],
        [(10, 16), (11, 14), (10, 12)],
        [(11, 18), (10, 16), (11, 14)],
    ]
    head_dys = [0, 0, 1, 0]
    for i in range(4):
        body = Canvas(32, 32)
        _draw_angler_body(body, head_dy=head_dys[i], body_dx=0, body_dy=0, scarf_frame=i, expression="cozy", arms_mode="mug", mug_steam=i)
        frames.append(_finalize_char_frame(body, steam_pts=steam_frames[i]))
    return assemble_strip(frames)
