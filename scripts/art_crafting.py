"""Hand-crafted Phase 4 pixel art: 5 Crafting Materials, 3 Passive Charms,
4 Angler Hats, 3 Custom Bobbers, and 3 Animated Dock Decor props.
Strict Cozy Riverbank 24 palette, zero #000000, 100% hard binary alpha.
"""

from __future__ import annotations
from typing import List
from palette import Canvas, assemble_strip


# =============================================================================
# 1. FIVE PASSIVE CRAFTING MATERIALS (16x16, 1 frame each)
# =============================================================================

def make_mat_driftwood() -> Canvas:
    """Weathered warm cedar driftwood branch with tiny emerald moss speck."""
    c = Canvas(16, 16)
    # Main diagonal log body
    pts = [
        (3, 11, "cedar_base"), (4, 11, "bark_dark"), (4, 10, "oak_warm"),
        (5, 10, "cedar_base"), (5, 9, "sand_highlight"), (6, 9, "oak_warm"),
        (6, 10, "bark_dark"), (7, 8, "sand_highlight"), (7, 9, "cedar_base"),
        (8, 8, "oak_warm"), (8, 9, "bark_dark"), (9, 7, "sand_highlight"),
        (9, 8, "cedar_base"), (10, 7, "oak_warm"), (10, 8, "bark_dark"),
        (11, 6, "sand_highlight"), (11, 7, "cedar_base"), (12, 5, "oak_warm"),
        (12, 6, "cedar_base"), (13, 5, "bark_dark"),
        # Upper fork twig
        (7, 7, "oak_warm"), (6, 6, "sand_highlight"), (6, 5, "oak_warm"),
        (5, 5, "cedar_base"),
        # Lower knot stub
        (9, 9, "cedar_base"), (10, 10, "bark_dark"), (11, 10, "oak_warm"),
        # Cozy moss specks growing on damp wood
        (7, 8, "sage_leaf"), (8, 7, "sprout_tip"), (9, 7, "pine_base"),
        (5, 10, "sage_leaf"),
    ]
    for x, y, col in pts:
        c.put(x, y, col)
    c.outline("ink_plum")
    return c


def make_mat_river_moss() -> Canvas:
    """Lush coiled emerald-sage river moss clump with morning dew highlight."""
    c = Canvas(16, 16)
    grid = [
        "......gg........",
        "....gPSSLg......",
        "...gPSSLLPg.....",
        "..gPPSSLLSSg....",
        "..gPMMPSSSPg....",
        ".gPPPMPPPSSPg...",
        ".gPMMMPPPMMPg...",
        "..gMMMMMMMMg....",
        "...gMMMMMMg.....",
    ]
    cmap = {
        "g": "moss_shadow",
        "M": "moss_shadow",
        "P": "pine_base",
        "S": "sage_leaf",
        "L": "sprout_tip",
    }
    for dy, row in enumerate(grid):
        for dx, ch in enumerate(row):
            if ch != ".":
                c.put(dx, 4 + dy, cmap[ch])
    # Sparkling dew drops on top
    c.put(6, 6, "water_foam")
    c.put(9, 8, "water_foam")
    c.put(10, 7, "sprout_tip")
    c.outline("ink_plum")
    return c


def make_mat_glow_pebble() -> Canvas:
    """Smooth river stone inlaid with luminous honey-gold mineral veins."""
    c = Canvas(16, 16)
    grid = [
        ".....RRRR.......",
        "...RRSSSSRR.....",
        "..RSSGGGGSSR....",
        "..RSGHHHHGSR....",
        ".RRSGGHHGGSRR...",
        ".RDMSSGGSSMD....",
        ".RDDMMGGMMDDR...",
        "..RDDDDDDDDR....",
        "....RRRRRR......",
    ]
    cmap = {
        "R": "deep_slate",
        "D": "river_deep",
        "M": "muted_stone",
        "S": "river_mid",
        "G": "amber_gold",
        "H": "honey_glow",
    }
    for dy, row in enumerate(grid):
        for dx, ch in enumerate(row):
            if ch != ".":
                c.put(1 + dx, 4 + dy, cmap[ch])
    c.outline("ink_plum")
    # Tiny glowing sparkle dot outside outline
    c.put(13, 3, "honey_glow")
    return c


def make_mat_river_pearl() -> Canvas:
    """Luminous freshwater pearl cradled inside an open river mussel shell."""
    c = Canvas(16, 16)
    # Upper open shell lid
    c.hline(4, 3, 8, "river_mid")
    c.hline(3, 4, 10, "denim_cozy")
    c.hline(3, 5, 10, "river_deep")
    c.put(5, 4, "river_shallow")
    c.put(7, 4, "river_shallow")
    c.put(9, 4, "river_shallow")
    # Lower shell cradle
    c.hline(3, 10, 10, "denim_cozy")
    c.hline(4, 11, 8, "river_deep")
    c.hline(5, 12, 6, "deep_slate")
    # Luminous pearl sphere in center (x=5..10, y=5..10)
    c.rect(6, 5, 4, 6, "cream_paper")
    c.rect(5, 6, 6, 4, "cream_paper")
    c.put(6, 6, "water_foam")
    c.put(7, 6, "water_foam")
    c.put(9, 9, "parchment_mid")
    c.put(8, 9, "parchment_mid")
    c.put(10, 8, "parchment_mid")
    c.outline("ink_plum")
    c.put(13, 4, "honey_glow")
    return c


def make_mat_golden_scale() -> Canvas:
    """Shimmering amber-honey koi scale with warm coral-gold sheen."""
    c = Canvas(16, 16)
    grid = [
        ".....HHHH.......",
        "...HHAAAACH.....",
        "..HAAHHHHACH....",
        "..HAHHHHAAAC....",
        ".HAAHHHAAAACC...",
        ".HAAAAAAAAACC...",
        "..CAAAAAACCC....",
        "...CCAAACCC.....",
        "....CCCCCC......",
        "......CC........",
    ]
    cmap = {
        "H": "honey_glow",
        "A": "amber_gold",
        "C": "coral_fish",
    }
    for dy, row in enumerate(grid):
        for dx, ch in enumerate(row):
            if ch != ".":
                c.put(1 + dx, 3 + dy, cmap[ch])
    c.outline("ink_plum")
    c.put(3, 3, "cream_paper")
    c.put(13, 11, "honey_glow")
    return c


# =============================================================================
# 2. THREE PASSIVE CHARMS (16x16, 1 frame each)
# =============================================================================

def make_charm_frog_bell() -> Canvas:
    """Golden brass bell with tiny emerald frog face & terracotta cord."""
    c = Canvas(16, 16)
    # Terracotta hanging loop
    c.hline(6, 2, 4, "terracotta")
    c.put(6, 3, "coral_fish")
    c.put(9, 3, "terracotta")
    # Golden bell dome
    c.hline(6, 4, 4, "honey_glow")
    c.hline(5, 5, 6, "amber_gold")
    c.hline(4, 6, 8, "amber_gold")
    c.hline(4, 7, 8, "amber_gold")
    c.hline(4, 8, 8, "oak_warm")
    c.hline(3, 9, 10, "amber_gold")
    c.hline(3, 10, 10, "cedar_base")
    # Cute frog eyes + smile embossed in emerald on bell face
    c.put(6, 6, "sage_leaf")
    c.put(9, 6, "sage_leaf")
    c.put(6, 7, "pine_base")
    c.put(7, 7, "sprout_tip")
    c.put(8, 7, "sprout_tip")
    c.put(9, 7, "pine_base")
    # Bell clapper + highlight
    c.put(7, 11, "honey_glow")
    c.put(8, 11, "amber_gold")
    c.put(5, 5, "cream_paper")
    c.outline("ink_plum")
    return c


def make_charm_raindrop() -> Canvas:
    """Crystal sky-teal raindrop amulet framed in warm oak bezel."""
    c = Canvas(16, 16)
    # Cord loop
    c.hline(7, 2, 2, "oak_warm")
    c.put(7, 3, "amber_gold")
    c.put(8, 3, "amber_gold")
    # Droplet crystal body
    c.put(7, 4, "water_foam")
    c.put(8, 4, "river_shallow")
    c.hline(6, 5, 4, "river_shallow")
    c.hline(5, 6, 6, "river_shallow")
    c.hline(5, 7, 6, "river_mid")
    c.hline(4, 8, 8, "river_mid")
    c.hline(4, 9, 8, "river_mid")
    c.hline(5, 10, 6, "river_deep")
    c.hline(6, 11, 4, "river_deep")
    # Inner specular shine
    c.put(6, 6, "water_foam")
    c.put(6, 7, "cream_paper")
    c.put(6, 8, "water_foam")
    # Gold bezel accents on sides
    c.put(4, 8, "amber_gold")
    c.put(11, 8, "amber_gold")
    c.put(7, 12, "amber_gold")
    c.put(8, 12, "oak_warm")
    c.outline("ink_plum")
    return c


def make_charm_golden_lure() -> Canvas:
    """Masterwork golden spinner lure with coral feather tail."""
    c = Canvas(16, 16)
    # Top line eye ring
    c.put(11, 3, "cream_paper")
    c.put(12, 3, "amber_gold")
    # Streamlined golden spoon body
    c.hline(8, 4, 4, "honey_glow")
    c.hline(6, 5, 6, "amber_gold")
    c.hline(5, 6, 6, "amber_gold")
    c.hline(5, 7, 5, "oak_warm")
    c.hline(6, 8, 3, "cedar_base")
    # Bright specular gleam
    c.put(8, 5, "cream_paper")
    c.put(7, 5, "honey_glow")
    # Lush coral/terracotta tail feathers bottom-left
    c.put(4, 8, "coral_fish")
    c.put(3, 9, "coral_fish")
    c.put(4, 9, "terracotta")
    c.put(5, 9, "soft_berry")
    c.put(2, 10, "terracotta")
    c.put(3, 10, "coral_fish")
    c.put(4, 10, "soft_berry")
    c.put(3, 11, "soft_berry")
    # Shiny hook barb
    c.put(6, 10, "water_foam")
    c.put(7, 11, "river_shallow")
    c.put(8, 10, "water_foam")
    c.outline("ink_plum")
    return c


# =============================================================================
# 3. FOUR ANGLER HATS (16x16, 1 frame each)
# Aligned so drawing at (char_x + 8 + body_dx, char_y + 3 + head_dy + body_dy)
# completely covers the default bucket hat (x=2..15, y=5..12) while leaving
# eyes at y>=13 completely transparent!
# =============================================================================

def make_hat_straw() -> Canvas:
    """Classic cozy cream bucket hat (matches Angler default, for Bag/Inspector icon)."""
    c = Canvas(16, 16)
    hat_grid = [
        "...PPPPPP...",
        "..PPPPPPPp..",
        ".PPPPPPPPpp.",
        ".TTTTTTTTTT.",
        "PPPPPPPPPppp",
        ".pppppppppp.",
    ]
    cmap = {"P": "cream_paper", "p": "parchment_mid", "T": "terracotta"}
    for dy, row in enumerate(hat_grid):
        for dx, ch in enumerate(row):
            if ch != ".":
                col = "soft_berry" if ch == "T" and dx >= 8 else cmap[ch]
                c.put(2 + dx, 6 + dy, col)
    c.outline("ink_plum")
    return c


def make_hat_rainhood() -> Canvas:
    """Cozy golden-amber fisherman's raincoat sou'wester hat."""
    c = Canvas(16, 16)
    grid = [
        "....HHHHHH....",
        "...HHAAAAAO...",
        "..HHAAAAAAAO..",
        "..HAAAAAAAAO..",
        ".HHAAOAAAAOOC.",
        "HHAAAAAAAAAAOC",
        ".OOAAAAAAAAOCC",
        "...OOOOOOOOO..",
    ]
    cmap = {
        "H": "honey_glow",
        "A": "amber_gold",
        "O": "oak_warm",
        "C": "cedar_base",
    }
    for dy, row in enumerate(grid):
        for dx, ch in enumerate(row):
            if ch != ".":
                c.put(1 + dx, 5 + dy, cmap[ch])
    c.outline("ink_plum")
    return c


def make_hat_bamboo() -> Canvas:
    """Wide woven sage & sand bamboo conical hat (Caping) with terracotta tie."""
    c = Canvas(16, 16)
    grid = [
        "......NN......",
        ".....NSSN.....",
        "....NSOOON....",
        "...NNSONSON...",
        "..NNSOOOOONN..",
        ".NNSOOTTTTOON.",
        "NNSOOOOOOOOOOC",
        ".CCOOOOOOOOCC.",
    ]
    cmap = {
        "N": "sand_highlight",
        "S": "sage_leaf",
        "O": "oak_warm",
        "C": "cedar_base",
        "T": "terracotta",
    }
    for dy, row in enumerate(grid):
        for dx, ch in enumerate(row):
            if ch != ".":
                c.put(1 + dx, 4 + dy, cmap[ch])
    # Extra wide caping rim tip on left & right
    c.put(0, 10, "sand_highlight")
    c.put(15, 10, "cedar_base")
    c.outline("ink_plum")
    return c


def make_hat_beanie() -> Canvas:
    """Snug terracotta/coral knit fisherman beanie with cream pom-pom."""
    c = Canvas(16, 16)
    # Fluffy cream pom-pom at top
    c.rect(7, 3, 3, 2, "cream_paper")
    c.put(9, 4, "parchment_mid")
    # Rounded knit crown
    grid = [
        "...CCCCCT....",
        "..CCCTCTTT...",
        ".CCCTCTTTS...",
        ".CCTCTTSSS...",
        "PPPPPPPPpppp.",
        ".pppppppppp..",
    ]
    cmap = {
        "C": "coral_fish",
        "T": "terracotta",
        "S": "soft_berry",
        "P": "cream_paper",
        "p": "parchment_mid",
    }
    for dy, row in enumerate(grid):
        for dx, ch in enumerate(row):
            if ch != ".":
                c.put(2 + dx, 6 + dy, cmap[ch])
    c.outline("ink_plum")
    return c


def make_hat_cap() -> Canvas:
    """Cozy pine-and-sage angler baseball cap facing left with forward visor bill."""
    c = Canvas(16, 16)
    grid = [
        "....SSSSPP....",
        "...SSPPPPPp...",
        "..SSPCCPPPPp..",
        "..SSPPPPPPpp..",
        "LLLLPPPPPPpp..",
        ".GGGppppppp...",
    ]
    cmap = {
        "S": "sage_leaf",
        "L": "sprout_tip",
        "P": "pine_base",
        "p": "moss_shadow",
        "G": "moss_shadow",
        "C": "cream_paper",
    }
    for dy, row in enumerate(grid):
        for dx, ch in enumerate(row):
            if ch != ".":
                c.put(1 + dx, 6 + dy, cmap[ch])
    # Extra crisp forward bill tip on left
    c.put(0, 10, "sage_leaf")
    c.put(1, 11, "pine_base")
    c.outline("ink_plum")
    return c


def make_hat_sunhat() -> Canvas:
    """Wide sunlit coastal straw sun hat with cheerful coral-fish ribbon."""
    c = Canvas(16, 16)
    grid = [
        "....NNNNNN....",
        "...NNNOOOON...",
        "...NNOOOOOO...",
        "...CCCCCCCC...",
        "NNNOOOOOOOOOCC",
        ".CCOOOOOOOOCC.",
    ]
    cmap = {
        "N": "sand_highlight",
        "O": "oak_warm",
        "C": "coral_fish",
    }
    for dy, row in enumerate(grid):
        for dx, ch in enumerate(row):
            if ch != ".":
                col = "cedar_base" if (ch == "C" and dy >= 4) else (
                    "terracotta" if (ch == "C" and dy == 3 and dx >= 9) else cmap[ch]
                )
                c.put(1 + dx, 6 + dy, col)
    # Wide sun brim tips left & right
    c.put(0, 10, "sand_highlight")
    c.put(15, 10, "cedar_base")
    c.outline("ink_plum")
    return c



# =============================================================================
# 4. THREE CUSTOM BOBBERS (12x12, 2 frames = 24x12)
# =============================================================================

def make_bobber_duck() -> Canvas:
    """Adorable bobbing carved golden-oak wooden duck float (2 frames)."""
    frames: List[Canvas] = []
    for i in range(2):
        c = Canvas(12, 12)
        dy = i
        # Head (left-facing tiny duckling)
        c.rect(3, 3 + dy, 3, 3, "amber_gold")
        c.put(3, 3 + dy, "honey_glow")
        c.put(4, 4 + dy, "ink_plum")  # tiny eye
        # Tiny coral beak pointing left
        c.put(2, 4 + dy, "coral_fish")
        # Plump duck body
        c.rect(3, 6 + dy, 6, 3, "amber_gold")
        c.hline(4, 6 + dy, 4, "honey_glow")
        c.hline(4, 7 + dy, 4, "oak_warm")  # wing ridge
        c.put(9, 5 + dy, "amber_gold")     # perky tail
        c.hline(4, 8 + dy, 5, "cedar_base")
        c.outline("ink_plum")
        # Crisp water foam ripple underneath
        c.hline(2, 10, 8, "water_foam")
        frames.append(c)
    return assemble_strip(frames)


def make_bobber_lotus() -> Canvas:
    """Blooming coral-berry lotus bud resting on a tiny emerald lilypad (2 frames)."""
    frames: List[Canvas] = []
    for i in range(2):
        c = Canvas(12, 12)
        dy = i
        # Lilypad base
        c.hline(2, 8 + dy, 8, "pine_base")
        c.hline(3, 7 + dy, 6, "sage_leaf")
        c.put(4, 7 + dy, "sprout_tip")
        # Lotus petals blooming upward
        c.put(5, 3 + dy, "cream_paper")
        c.put(6, 3 + dy, "coral_fish")
        c.hline(4, 4 + dy, 4, "coral_fish")
        c.put(5, 4 + dy, "cream_paper")
        c.hline(3, 5 + dy, 6, "coral_fish")
        c.put(5, 5 + dy, "honey_glow")
        c.put(6, 5 + dy, "amber_gold")
        c.hline(4, 6 + dy, 4, "soft_berry")
        c.outline("ink_plum")
        c.hline(2, 10, 8, "water_foam")
        frames.append(c)
    return assemble_strip(frames)


def make_bobber_lantern() -> Canvas:
    """Floating warm paper lantern float (glows bright at Evening/Night, 2 frames)."""
    frames: List[Canvas] = []
    for i in range(2):
        c = Canvas(12, 12)
        dy = i
        # Wooden floating base ring
        c.hline(3, 8 + dy, 6, "cedar_base")
        c.hline(4, 8 + dy, 4, "oak_warm")
        # Paper lantern globe
        c.hline(4, 3 + dy, 4, "bark_dark")
        c.rect(3, 4 + dy, 6, 4, "amber_gold")
        c.rect(4, 4 + dy, 4, 3, "honey_glow")
        if i == 0:
            c.rect(5, 5 + dy, 2, 2, "cream_paper")
        else:
            c.put(5, 5 + dy, "cream_paper")
            c.put(6, 5 + dy, "honey_glow")
        # Subtle lantern rib lines
        c.put(3, 5 + dy, "terracotta")
        c.put(8, 5 + dy, "terracotta")
        c.outline("ink_plum")
        c.hline(3, 10, 6, "amber_gold" if i == 0 else "honey_glow")
        frames.append(c)
    return assemble_strip(frames)


# =============================================================================
# 5. THREE ANIMATED DOCK DECOR PROPS (16x16, 2 frames = 32x16)
# Placed right on the wooden pier in both Main Diorama & Bottom Promenade!
# =============================================================================

def make_decor_coffee() -> Canvas:
    """Cozy terracotta coffee mug with rising animated steam wisps (2 frames)."""
    frames: List[Canvas] = []
    for i in range(2):
        c = Canvas(16, 16)
        # Wooden saucer coaster
        c.hline(3, 14, 10, "cedar_base")
        c.hline(4, 13, 8, "oak_warm")
        # Mug body
        c.rect(4, 7, 7, 6, "terracotta")
        c.rect(4, 7, 2, 6, "coral_fish")
        c.hline(4, 9, 7, "cream_paper")  # cozy stripe
        c.hline(5, 7, 5, "bark_dark")    # hot dark coffee rim
        # Mug handle on right
        c.put(11, 8, "coral_fish")
        c.put(12, 9, "terracotta")
        c.put(12, 10, "terracotta")
        c.put(11, 11, "soft_berry")
        c.outline("ink_plum")
        # Animated gentle steam wisps above mug (outside outline for airy look)
        if i == 0:
            c.put(6, 5, "cream_paper")
            c.put(7, 4, "parchment_mid")
            c.put(6, 2, "cream_paper")
            c.put(9, 5, "parchment_mid")
            c.put(10, 3, "cream_paper")
        else:
            c.put(7, 5, "cream_paper")
            c.put(6, 3, "parchment_mid")
            c.put(7, 1, "cream_paper")
            c.put(10, 4, "parchment_mid")
            c.put(9, 2, "cream_paper")
        frames.append(c)
    return assemble_strip(frames)


def make_decor_bonsai() -> Canvas:
    """Miniature mossy cedar bonsai tree in ceramic pot with leaf sway (2 frames)."""
    frames: List[Canvas] = []
    for i in range(2):
        c = Canvas(16, 16)
        dx = i  # subtle 1px breeze sway on top foliage pad
        # Ceramic river-blue bonsai tray pot
        c.hline(4, 12, 8, "river_shallow")
        c.rect(4, 13, 8, 2, "denim_cozy")
        c.hline(5, 14, 6, "river_deep")
        # Moss soil base
        c.hline(5, 11, 6, "sage_leaf")
        # Curving gnarled bonsai trunk
        c.put(7, 10, "bark_dark")
        c.put(8, 10, "cedar_base")
        c.put(8, 9, "cedar_base")
        c.put(9, 8, "oak_warm")
        c.put(8, 7, "cedar_base")
        c.put(7, 6, "oak_warm")
        # Left low foliage pad
        c.hline(3, 8, 4, "pine_base")
        c.hline(3, 7, 4, "sage_leaf")
        c.put(4, 7, "sprout_tip")
        # Upper crown canopy pad (gently sways)
        c.hline(5 + dx, 5, 6, "moss_shadow")
        c.hline(4 + dx, 4, 8, "pine_base")
        c.hline(5 + dx, 3, 6, "sage_leaf")
        c.hline(6 + dx, 2, 4, "sprout_tip")
        # Right lower accent pad
        c.hline(10, 7, 3, "pine_base")
        c.hline(10, 6, 3, "sage_leaf")
        c.put(11, 6, "sprout_tip")
        c.outline("ink_plum")
        frames.append(c)
    return assemble_strip(frames)


def make_decor_windchime() -> Canvas:
    """Bamboo arch stand with dangling wooden chime & swaying coral paper slip (2 frames)."""
    frames: List[Canvas] = []
    for i in range(2):
        c = Canvas(16, 16)
        sway = i  # gentle breeze swing
        # Stand base
        c.hline(3, 14, 10, "cedar_base")
        c.hline(4, 13, 8, "oak_warm")
        # Vertical bamboo post on right + top crossbar
        for y in range(3, 13):
            c.put(11, y, "pine_base" if y % 3 != 0 else "sprout_tip")
            c.put(12, y, "moss_shadow")
        c.hline(4, 3, 8, "sage_leaf")
        c.hline(4, 2, 7, "sprout_tip")
        # Hanging glass/ceramic bell dome
        c.put(7, 4, "cream_paper")
        c.hline(6, 5, 3, "river_shallow")
        c.hline(5, 6, 5, "water_foam")
        c.hline(5, 7, 5, "river_mid")
        # Dangling chime string + swaying coral/cream Tanzaku wish strip
        c.put(7, 8, "amber_gold")
        c.put(7 + sway, 9, "coral_fish")
        c.put(7 + sway, 10, "coral_fish")
        c.put(7 + sway, 11, "cream_paper")
        c.put(8 + sway, 10, "terracotta")
        c.put(8 + sway, 11, "parchment_mid")
        c.outline("ink_plum")
        frames.append(c)
    return assemble_strip(frames)


# =============================================================================
# 6. FEATURE 21 EXCLUSIVE JOURNAL & COZY BUNDLE COSMETICS (5 NEW SPRITES)
# =============================================================================

def make_hat_keeper_crown() -> Canvas:
    """Grandpa's Golden Keeper Straw Crown with emerald laurel & honey-gold band (Finale Reward)."""
    c = Canvas(16, 16)
    # Tiny golden crown peak + emerald laurel buds on top
    c.put(6, 3, "honey_glow")
    c.put(8, 2, "cream_paper")
    c.put(8, 3, "amber_gold")
    c.put(10, 3, "honey_glow")
    grid = [
        "...SHHHHHHS...",
        "..SSAAAAAAAS..",
        "..HAAAAAAAAO..",
        ".TTTTGHHGTTTT.",
        "HHAAAAAAAAAOOC",
        ".CCOOOOOOOOCC.",
    ]
    cmap = {
        "H": "honey_glow",
        "A": "amber_gold",
        "O": "oak_warm",
        "C": "cedar_base",
        "S": "sage_leaf",
        "G": "sprout_tip",
        "T": "terracotta",
    }
    for dy, row in enumerate(grid):
        for dx, ch in enumerate(row):
            if ch != ".":
                c.put(1 + dx, 5 + dy, cmap[ch])
    c.put(0, 9, "honey_glow")
    c.put(15, 9, "cedar_base")
    c.outline("ink_plum")
    return c


def make_bobber_lily() -> Canvas:
    """Blooming cream & honey River Lily floating on a vibrant sage lilypad (2 frames)."""
    frames: List[Canvas] = []
    for i in range(2):
        c = Canvas(12, 12)
        dy = i
        c.hline(2, 8 + dy, 8, "pine_base")
        c.hline(3, 7 + dy, 6, "sage_leaf")
        c.put(4, 7 + dy, "sprout_tip")
        # White/cream waterlily petals with golden stamen center
        c.put(4, 4 + dy, "cream_paper")
        c.put(7, 4 + dy, "cream_paper")
        c.hline(3, 5 + dy, 6, "cream_paper")
        c.put(5, 4 + dy, "honey_glow")
        c.put(6, 4 + dy, "amber_gold")
        c.put(5, 5 + dy, "amber_gold")
        c.put(6, 5 + dy, "honey_glow")
        c.hline(4, 6 + dy, 4, "parchment_mid")
        c.outline("ink_plum")
        c.hline(2, 10, 8, "water_foam")
        frames.append(c)
    return assemble_strip(frames)


def make_bobber_shell() -> Canvas:
    """Gleaming coral & pearl scallop shell bobber (Coral Cove Bundle, 2 frames)."""
    frames: List[Canvas] = []
    for i in range(2):
        c = Canvas(12, 12)
        dy = i
        # Scallop shell fan
        c.hline(4, 3 + dy, 4, "peach_skin")
        c.hline(3, 4 + dy, 6, "coral_fish")
        c.hline(3, 5 + dy, 6, "coral_fish")
        c.put(5, 4 + dy, "cream_paper")  # gleaming pearl highlight
        c.put(6, 5 + dy, "honey_glow")
        c.hline(3, 6 + dy, 6, "terracotta")
        c.hline(4, 7 + dy, 4, "soft_berry")
        c.hline(5, 8 + dy, 2, "cedar_base")
        c.outline("ink_plum")
        c.hline(2, 10, 8, "water_foam")
        frames.append(c)
    return assemble_strip(frames)


def make_decor_teapot() -> Canvas:
    """Celadon/jade zen ceramic teapot with delicate rising tea steam (Bamboo Bundle, 2 frames)."""
    frames: List[Canvas] = []
    for i in range(2):
        c = Canvas(16, 16)
        # Bamboo wooden tea tray
        c.hline(2, 14, 12, "cedar_base")
        c.hline(3, 13, 10, "oak_warm")
        # Rounded jade/sage teapot belly
        c.hline(6, 6, 4, "sprout_tip")
        c.put(7, 5, "amber_gold")  # tiny brass lid knob
        c.put(8, 5, "oak_warm")
        c.rect(4, 7, 8, 5, "sage_leaf")
        c.rect(4, 7, 3, 4, "sprout_tip")
        c.hline(5, 11, 6, "pine_base")
        c.hline(6, 12, 4, "moss_shadow")
        # Curved spout on left & woven bamboo handle on right
        c.put(3, 8, "sprout_tip")
        c.put(2, 7, "sage_leaf")
        c.put(12, 8, "oak_warm")
        c.put(13, 9, "cedar_base")
        c.put(13, 10, "cedar_base")
        c.put(12, 11, "cedar_base")
        c.outline("ink_plum")
        # Delicate steam wisps above spout
        if i == 0:
            c.put(2, 5, "cream_paper")
            c.put(3, 3, "parchment_mid")
            c.put(2, 2, "cream_paper")
        else:
            c.put(3, 5, "cream_paper")
            c.put(2, 3, "parchment_mid")
            c.put(3, 1, "cream_paper")
        frames.append(c)
    return assemble_strip(frames)


def make_decor_maple_lamp() -> Canvas:
    """Autumn maple wood pier lantern glowing warm honey-amber with crimson leaf trim (2 frames)."""
    frames: List[Canvas] = []
    for i in range(2):
        c = Canvas(16, 16)
        # Stone/cedar pedestal base
        c.hline(4, 14, 8, "bark_dark")
        c.hline(5, 13, 6, "cedar_base")
        # Timber lantern pillars & glowing amber paper window
        c.rect(5, 6, 6, 7, "cedar_base")
        c.rect(6, 7, 4, 5, "amber_gold")
        c.rect(7, 8, 2, 3, "honey_glow")
        if i == 0:
            c.put(7, 9, "cream_paper")
            c.put(8, 8, "cream_paper")
        else:
            c.put(7, 8, "cream_paper")
            c.put(8, 9, "honey_glow")
        # Sloped autumn terracotta roof + golden maple leaf accent
        c.hline(3, 5, 10, "terracotta")
        c.hline(4, 4, 8, "coral_fish")
        c.hline(6, 3, 4, "amber_gold")
        c.put(7, 2, "honey_glow")
        c.put(8, 2, "coral_fish")
        # Tiny fallen crimson maple leaf resting on base
        c.put(11, 12, "coral_fish")
        c.put(12, 13, "terracotta")
        c.outline("ink_plum")
        frames.append(c)
    return assemble_strip(frames)
