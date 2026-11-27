"""Hand-crafted pixel art for Fish (12), Props/Bait (5), VFX (6), and UI Kit (2)."""

from __future__ import annotations
from typing import List
from palette import Canvas, assemble_strip


# =============================================================================
# B. FISH (16x16 px, 1 frame each, facing LEFT)
# =============================================================================

def make_fish_carp() -> Canvas:
    """Plump river carp (Ikan Mas): Coral Fish body, Sand Highlight belly, clean fins."""
    grid = [
        "................",
        "................",
        "......KKKK......",
        ".....KTTTTK.....",
        "...KKTffffKK..K.",
        "..KTTffffffTK.TK",
        ".KTKfffffffTKfTK",
        ".KffKffffffKTffK",
        ".KfffNNffffTfffK",
        "..KNNNNNfffKffTK",
        "...KKNNNNNKK.TK.",
        ".....KffKK....K.",
        "......KK........",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    # Crisp bright eye highlight & plump belly detail
    c.put(3, 6, "ink_plum")
    c.put(4, 5, "cream_paper")  # tiny specular sheen on forehead
    c.put(7, 6, "sand_highlight")  # scale shimmer
    c.put(9, 7, "terracotta")      # scale shadow
    return c


def make_fish_catfish() -> Canvas:
    """Sleek elongated catfish (Lele): Deep Slate/Muted Stone body, clear 2px whiskers."""
    grid = [
        "................",
        "................",
        "................",
        ".......KKKK.....",
        "....KKKSSSSKK..K",
        "..KKSMMMMMSSKKMK",
        ".KSMKMMMMMMMSMMK",
        "KSSMMMMMMMMMSSK.",
        ".KMMpppppppMSMK.",
        "..KKpppppppKKMMK",
        "....KKMMMMK...KK",
        "......KKKK......",
        "................",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    # Two clear sleek whiskers extending left from snout
    c.put(0, 6, "ink_plum")
    c.put(1, 6, "muted_stone")
    c.put(0, 9, "ink_plum")
    c.put(1, 8, "muted_stone")
    c.put(0, 10, "ink_plum")
    # Crisp eye & sleek highlight
    c.put(4, 6, "ink_plum")
    c.put(6, 5, "water_foam")
    c.put(9, 6, "deep_slate")
    return c


def make_fish_snakehead() -> Canvas:
    """Moss Snakehead (Gabus): streamlined predator silhouette with mottled camo & fanned tail."""
    grid = [
        "................",
        "................",
        "................",
        ".....KKKKKK.....",
        "...KKGGGGGGKK.KK",
        "..KGLgLLlGGgKKGK",
        ".KGgKLLLLgLLgLGK",
        "KGGLLgGGgLLlGGGK",
        ".KllppLLggLLKKGK",
        "..KKpppppppK..KK",
        "....KKKKKKKK....",
        "................",
        "................",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    # Expressive amber predator eye & crisp mottled moss camo
    c.put(3, 6, "amber_gold")
    c.put(4, 6, "ink_plum")
    c.put(6, 5, "sprout_tip")
    c.put(9, 6, "moss_shadow")
    c.put(13, 6, "sage_leaf")
    c.put(13, 7, "pine_base")
    c.put(14, 7, "ink_plum")
    return c


def make_fish_koi() -> Canvas:
    """Elegant Crimson Koi: Cream Paper base with Terracotta & Amber Gold patches."""
    grid = [
        "................",
        "................",
        "......KKKK......",
        ".....KPPPPK...KK",
        "...KKPTTPPKK.KPK",
        "..KPPTTPPAPKKPPK",
        ".KPKPPTTPAAPPPpK",
        ".KPPKPPPPPAPPppK",
        ".KPPPpPPPPPTPPpK",
        "..KpppPPpTTKPPpK",
        "...KKpPPpKK.KPK.",
        ".....KPPK....KK.",
        "......KK........",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(3, 6, "ink_plum")
    c.put(13, 5, "terracotta")
    c.put(14, 7, "amber_gold")
    c.put(13, 9, "cream_paper")
    return c


def make_fish_golden_carp() -> Canvas:
    """Rare Golden Carp: Amber Gold to Honey Glow sheen with flowing ornate tail."""
    grid = [
        "................",
        ".....H..........",
        "......KKKK...KK.",
        ".....KAAAAK.KHHK",
        "...KKAHHHAAKKAAK",
        "..KAAHHHHAAAKAHK",
        ".KAKAHHHHAAAKHHK",
        ".KAAKAAAAHHAKAAK",
        ".KAAOAAAAHHAAAHK",
        "..KOOAAAAAOKAAHK",
        "...KKOAAOOK.KAAK",
        ".....KAAK....KK.",
        "......KK........",
        "..........H.....",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(3, 6, "ink_plum")
    c.put(5, 5, "cream_paper")
    c.put(13, 4, "honey_glow")
    c.put(14, 6, "honey_glow")
    c.put(13, 9, "amber_gold")
    return c


def make_fish_loach() -> Canvas:
    """Slender River Loach (Ikan Seluang): darting silver-cream minnow with shallow-river stripe."""
    grid = [
        "................",
        "................",
        "................",
        "................",
        "......KKKK......",
        "...KKKwwwwKK..KK",
        "..KwwWWWWWWwKKWK",
        ".KwKWWPPPPPPwWWK",
        "KwwWPPrrrrrPPwK.",
        ".KPPPPPNNNNPPWK.",
        "..KKPNNNNNPPKKWK",
        "....KKKKKKKK..KK",
        "................",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(3, 7, "ink_plum")
    c.put(4, 6, "cream_paper")
    c.put(13, 7, "river_shallow")
    c.put(13, 9, "river_shallow")
    return c


def make_fish_bluegill() -> Canvas:
    """Sunlit Bluegill (Ikan Sepat): tall round panfish with blue-teal bars and warm amber belly."""
    grid = [
        "................",
        ".....KKKKKK.....",
        "....KrwrwrwK....",
        "...KrwWwrWwrK.KK",
        "..KrwWwrrWwrrKAK",
        ".KrKwWrwwrWrrKAK",
        ".KrwKwrrwwrwrAAK",
        "KrwWTrwrwwrwrAAK",
        ".KwWAArrwrwrAAK.",
        "..KAAAArrAAAKAK.",
        "...KAAHHAAAK.KK.",
        "....KKAAAKK.....",
        ".....KKKKK......",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(3, 5, "ink_plum")
    c.put(4, 5, "cream_paper")
    c.put(5, 7, "terracotta")  # distinctive gill spot
    c.put(13, 6, "amber_gold")
    c.put(14, 7, "oak_warm")
    return c


def make_fish_trout() -> Canvas:
    """Morning Trout: spotted pine-sage back, rainbow coral/berry stripe, cream belly."""
    grid = [
        "................",
        "................",
        "......KKKK......",
        ".....KGGGGK...KK",
        "...KKGLgLLGKKKGK",
        "..KGLgLLlLgGKKLK",
        ".KGLKLLLLLLgLKLK",
        "KGfKffEffEffEfGK",
        ".KffPPffEffPPfGK",
        "..KPPPPPPPPPKKLK",
        "...KKppppppKKKGK",
        ".....KppKK....KK",
        "......KK........",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(3, 6, "ink_plum")
    c.put(4, 5, "cream_paper")
    c.put(6, 5, "moss_shadow")
    c.put(9, 5, "moss_shadow")
    c.put(11, 6, "sprout_tip")
    return c


def make_fish_eel() -> Canvas:
    """Lantern Eel (Belut Lentera): sleek sinuous S-wave eel with glowing amber lantern spots."""
    grid = [
        "................",
        "................",
        "................",
        "................",
        ".......KKKKK....",
        "......KRRRRRK...",
        ".KKKKKRRrAHRRK..",
        "KRHKKRRrKKRRrRK.",
        "KRRRRRrK..KRRrKK",
        ".KKKKKK....KRAHK",
        "............KKRK",
        ".............KK.",
        "................",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(2, 7, "honey_glow")   # bright glowing eye
    c.put(3, 7, "ink_plum")
    c.put(5, 7, "amber_gold")   # first lantern spot near neck
    c.put(9, 6, "amber_gold")   # mid-crest lantern spot
    c.put(10, 6, "honey_glow")
    c.put(13, 9, "amber_gold")  # tail lantern spot
    c.put(14, 9, "honey_glow")
    c.put(8, 4, "river_shallow")  # subtle dorsal crest glint
    return c


def make_fish_arowana() -> Canvas:
    """Silver Arowana (Arwana Perak): regal elongated dragon-fish with metallic scales & berry fins."""
    grid = [
        "................",
        "................",
        "................",
        "......KKKKKK....",
        "..KKKKfEfEfEKK.K",
        ".KWwKWPPPPPPwKKK",
        "KWWwKWWwWPwWPwEK",
        "KPPWWPWwWPwWPPfK",
        ".KKPPWWPPPPWPPKK",
        "...KKfEfEfEfKK.K",
        ".....KKKKKKK....",
        "................",
        "................",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    # Upturned dragon jaw with twin golden barbels
    c.put(0, 7, "amber_gold")
    c.put(1, 8, "amber_gold")
    # Crisp eye & metallic dragon scale glints
    c.put(3, 6, "ink_plum")
    c.put(4, 5, "cream_paper")
    c.put(7, 6, "river_shallow")
    c.put(10, 6, "river_shallow")
    # Sweeping berry-coral tail fan
    c.put(14, 5, "soft_berry")
    c.put(15, 5, "ink_plum")
    c.put(15, 6, "coral_fish")
    c.put(15, 7, "coral_fish")
    c.put(14, 8, "soft_berry")
    c.put(15, 8, "ink_plum")
    c.put(14, 9, "ink_plum")
    return c


def make_fish_turtle() -> Canvas:
    """Jade River Turtle (Kura Giok): domed hexagonal jade shell with cozy head & flippers."""
    grid = [
        "................",
        "................",
        "......KKKKK.....",
        ".....KGLlLGK....",
        "....KGLgLgLGK...",
        ".KKKGLgLLLgLGK..",
        "KLlKGGgLLLgGGGK.",
        "KLLKllLLLLLlllKK",
        "KLLKKKKggggKKKK.",
        ".KKKNNNNNNNNNK..",
        "...KLLKNNKKLLK..",
        "..KLLK.KK..KLLK.",
        "..KKK.......KKK.",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    # Cute dark eye + happy cheek highlight
    c.put(2, 6, "ink_plum")
    c.put(1, 6, "sprout_tip")
    # Crisp hexagonal shell highlights
    c.put(7, 4, "sprout_tip")
    c.put(9, 4, "sprout_tip")
    c.put(8, 6, "sage_leaf")
    c.put(13, 7, "pine_base")  # tiny tail
    return c


def make_fish_spirit_koi() -> Canvas:
    """Mythic River Spirit Koi: luminous water-foam & cream body, berry/gold markings, veil tail."""
    grid = [
        "....H...........",
        "......KKKK...KK.",
        ".....KWWWWK.KWHK",
        "...KKWWEEWWKKWWK",
        "..KWWPEEPPWWKWHK",
        ".KWKWPPPHHPWKPPK",
        ".KWWKWPPHHPPKWPK",
        ".KWWPWEEPPWWKHHK",
        "..KWWPWEEWWWKWWK",
        "...KKWWPPWWK.KPK",
        ".....KWHWK...KHK",
        "......KKK.....KK",
        "...........H....",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(3, 5, "ink_plum")
    c.put(4, 4, "cream_paper")
    c.put(8, 5, "honey_glow")
    c.put(9, 5, "amber_gold")
    c.put(13, 3, "soft_berry")
    c.put(14, 7, "honey_glow")
    c.put(1, 10, "honey_glow")  # floating spirit wisp
    return c



# =============================================================================
# E. PROPS & BAIT
# =============================================================================

def make_prop_bobber() -> Canvas:
    """2 frames (16x8 px): Red-and-white bobber; frame 2 dips 1px down with foam glint."""
    f0 = Canvas(8, 8)
    grid0 = [
        "...KK...",
        "..KTTK..",
        ".KffTTK.",
        ".KTTTTK.",
        ".KPPPPK.",
        "..KppK..",
        "...KK...",
        "........",
    ]
    f0.blit_grid(grid0)
    f0.put(3, 2, "cream_paper")  # tiny glossy dot on red top

    f1 = f0.shifted(0, 1)
    # Subtle water foam pixel flanking waterline on dip
    f1.put(0, 6, "water_foam")
    f1.put(7, 6, "water_foam")
    return assemble_strip([f0, f1])


def make_prop_lantern() -> Canvas:
    """3 frames (48x16 px): Small iron dock lantern (0=off, 1=warm glow, 2=brighter flicker)."""
    def build(state: int) -> Canvas:
        c = Canvas(16, 16)
        base_grid = [
            "......KKKK......",
            ".....KSMMSK.....",
            "....KSSMMSSK....",
            "...KKKKKKKKKK...",
            "....KSMMMMSK....",
            "....KSggggSK....",
            "....KSggggSK....",
            "....KSggggSK....",
            "....KSggggSK....",
            "....KSggggSK....",
            "....KSMMMMSK....",
            "...KKSSSSSSKK...",
            "....KSSMMSSK....",
            ".....KSSSSK.....",
            "....KKSSSSKK....",
            "....KKKKKKKK....",
        ]
        # Replace placeholder 'g' glass interior depending on state
        c.blit_grid(base_grid)
        if state == 0:
            # Daytime OFF: cool muted glass pane with subtle reflection
            c.rect(6, 5, 4, 5, "river_shallow")
            c.vline(6, 5, 4, "water_foam")
            c.vline(9, 6, 4, "river_mid")
            # Vertical iron bar
            c.put(8, 5, "deep_slate")
            c.put(8, 9, "deep_slate")
        elif state == 1:
            # Nighttime ON: warm cozy amber + honey flame
            c.rect(6, 5, 4, 5, "amber_gold")
            c.rect(7, 6, 2, 3, "honey_glow")
            c.put(7, 7, "cream_paper")
            # Crisp 1px warm light rays outside glass (hard alpha)
            for rx, ry in [(3, 6), (2, 7), (3, 8), (12, 6), (13, 7), (12, 8)]:
                c.put(rx, ry, "amber_gold")
            for rx, ry in [(3, 7), (12, 7)]:
                c.put(rx, ry, "honey_glow")
        else:
            # Nighttime BRIGHT FLICKER: slightly brighter core & sparkling outer rays
            c.rect(6, 5, 4, 5, "honey_glow")
            c.rect(7, 6, 2, 3, "cream_paper")
            c.hline(6, 9, 4, "amber_gold")
            for rx, ry in [(2, 5), (1, 7), (2, 9), (13, 5), (14, 7), (13, 9), (7, 1), (8, 1)]:
                c.put(rx, ry, "amber_gold")
            for rx, ry in [(3, 6), (3, 7), (3, 8), (12, 6), (12, 7), (12, 8)]:
                c.put(rx, ry, "honey_glow")
        return c

    return assemble_strip([build(0), build(1), build(2)])


def make_bait_worm() -> Canvas:
    """16x16 px: Classic rustic bait tin with cute earthworm peeking over rim."""
    grid = [
        "................",
        ".......KKK......",
        "......KFFTK.....",
        ".....KFFKTK.....",
        ".....KFTK.......",
        "...KKKFTKKKK....",
        "..KMMKFFKMMMK...",
        ".KMWWMMMMWWMMK..",
        ".KSSSMMMMMMSSK..",
        ".KSCCOOOOOCCSK..",
        ".KSCOONNNOOCSK..",
        ".KSCCOOOOOCCSK..",
        ".KSSSMMMMMMSSK..",
        "..KSSSSSSSSSK...",
        "...KKKKKKKKK....",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    # Cute tiny eye on worm + tin highlight
    c.put(7, 2, "ink_plum")
    c.put(3, 7, "cream_paper")
    return c


def make_bait_star() -> Canvas:
    """16x16 px: Productivity reward glowing star-bait in Amber Gold & Honey Glow."""
    grid = [
        "................",
        ".......KK.......",
        "......KHHK......",
        "......KHHK......",
        ".....KHPPKK.....",
        ".KKKKHPHAAKKKK..",
        "KHHHHHPPHAAAAAK.",
        ".KAAHHPPAAAAAK..",
        "..KAAAHHAAAAK...",
        "...KAAHHAAAK....",
        "...KAAKKAAAK....",
        "..KAAK..KAAOK...",
        "..KAK....KOOK...",
        "..KK......KK....",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    # Subtle floating magic glints
    c.put(2, 2, "honey_glow")
    c.put(13, 3, "amber_gold")
    c.put(13, 12, "honey_glow")
    return c


def make_bait_moss() -> Canvas:
    """16x16 px: Moss Crumb bait — lush jade moss ball with tiny berry & sprout crumbs."""
    grid = [
        "................",
        "................",
        "......KKKK......",
        "....KKllLLKK....",
        "...KlLLLLGGLK...",
        "..KllLLGGLgGLK..",
        "..KLLgGLLGggGK..",
        ".KLLGGLlLLGggGK.",
        ".KGGgGLlLGgEGGK.",
        ".KGGggGGGGgEGEK.",
        "..KggGggggGGgK..",
        "..KKggggggggKK..",
        "....KKKKKKKK....",
        "................",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    # Tiny glowing moss specks & crumb texture
    c.put(5, 4, "sprout_tip")
    c.put(9, 6, "sprout_tip")
    c.put(11, 8, "coral_fish")
    c.put(4, 10, "sage_leaf")
    return c


def make_bait_firefly() -> Canvas:
    """16x16 px: Glow Firefly bait — cozy glass jar with two warm glowing river fireflies inside."""
    grid = [
        "................",
        ".....KKKKKK.....",
        "....KOOOOOOK....",
        "....KCCCCCCK....",
        "...KKKKKKKKKK...",
        "...KwWPPPPWwK...",
        "..KwWPPAAAPWwK..",
        "..KwPPPHHPPPwK..",
        "..KwPPPAAPPPwK..",
        "..KwPPPPPAPPwK..",
        "..KwWPPPPHPPwK..",
        "..KwWPPPAAPWwK..",
        "...KwwWWWWwwK...",
        "....KKKKKKKK....",
        "................",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    # Bright glowing cores & subtle outer magic glint
    c.put(7, 7, "honey_glow")
    c.put(8, 7, "cream_paper")
    c.put(9, 10, "honey_glow")
    c.put(1, 5, "amber_gold")
    c.put(14, 8, "honey_glow")
    return c


def make_loot_bottle() -> Canvas:
    """16x16 px: Tilted glass message bottle with cork stopper & rolled parchment scroll inside."""
    grid = [
        "................",
        "..........KKK...",
        ".........KOOCK..",
        "........KKCCK...",
        ".......KwWKK....",
        "......KwWK......",
        "....KKwWwKK.....",
        "...KwWPPPwWK....",
        "..KwWPPpTPwWK...",
        "..KwPPpTPppwK...",
        ".KwWPPppPPpwK...",
        ".KwWppPPppwrK...",
        "..KwwppppwrK....",
        "...KwwrrrwK.....",
        "....KKKKKK......",
        "................",
    ]
    c = Canvas(16, 16)
    c.blit_grid(grid)
    c.put(3, 8, "cream_paper")  # crisp glass glint
    c.put(4, 7, "water_foam")
    return c


# =============================================================================
# F. VFX & AMBIENT PARTICLES
# =============================================================================

def make_vfx_splash() -> Canvas:
    """4 frames (64x16 px): Crisp expanding water splash droplets."""
    f0 = Canvas(16, 16)
    f0.blit_grid([
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        ".......W........",
        "......WwW.......",
        ".....wWWwW......",
        "....wWWWWWw.....",
        "...rWWWWWWWr....",
        "....rwwwwwr.....",
        "................",
        "................",
        "................",
        "................",
    ])

    f1 = Canvas(16, 16)
    f1.blit_grid([
        "................",
        "................",
        "................",
        "......W..W......",
        "....W......W....",
        ".....w....w.....",
        "...W..w..w..W...",
        ".......WW.......",
        "....wW.WW.Ww....",
        "..rwWWwwwwWWr...",
        ".rwWwwwwwwwwWr..",
        "..rwwWWWWWWwr...",
        "....rrwwwwrr....",
        "................",
        "................",
        "................",
    ])

    f2 = Canvas(16, 16)
    f2.blit_grid([
        "................",
        "................",
        "...W........W...",
        "................",
        ".W....W..W....W.",
        "................",
        "..w..........w..",
        "................",
        "...w........w...",
        ".rW..w....w..Wr.",
        "rWWw..rwwr..wWWr",
        ".rwwwWWWWWWwwwr.",
        "...rrrwwwwrrr...",
        "................",
        "................",
        "................",
    ])

    f3 = Canvas(16, 16)
    f3.blit_grid([
        "................",
        "................",
        "................",
        "................",
        "................",
        ".w............w.",
        "................",
        "................",
        "..r..........r..",
        "....w......w....",
        ".r...ww..ww...r.",
        "..rw........wr..",
        "....rwwWWwwr....",
        "................",
        "................",
        "................",
    ])
    return assemble_strip([f0, f1, f2, f3])


def make_vfx_alert() -> Canvas:
    """2 frames (16x12 px): Small crisp speech bubble with '!' in Amber Gold & Ink Plum outline."""
    f0 = Canvas(8, 12)
    f0.blit_grid([
        "........",
        ".KKKKKK.",
        "KPPPPPPK",
        "KPPATPPK",
        "KPPATPPK",
        "KPPATPPK",
        "KPPPPPPK",
        "KPPAAPPK",
        "KPPPPPPK",
        ".KKKPKK.",
        "...KPK..",
        "....K...",
    ])
    # Bold high-contrast '!' (Amber Gold + Terracotta right edge for crisp readability on cream)
    f0.put(3, 3, "terracotta")
    f0.put(4, 3, "amber_gold")
    f0.put(3, 4, "terracotta")
    f0.put(4, 4, "amber_gold")
    f0.put(3, 5, "terracotta")
    f0.put(4, 5, "amber_gold")
    f0.put(3, 7, "terracotta")
    f0.put(4, 7, "amber_gold")

    # Frame 1 bounces 1px upward!
    f1 = f0.shifted(0, -1)
    return assemble_strip([f0, f1])


def make_vfx_sparkle() -> Canvas:
    """4 frames (48x12 px): 4-point star sparkle growing & fading."""
    f0 = Canvas(12, 12)
    f0.blit_grid([
        "............",
        "............",
        "............",
        "............",
        ".....A......",
        "....AHA.....",
        ".....A......",
        "............",
        "............",
        "............",
        "............",
        "............",
    ])

    f1 = Canvas(12, 12)
    f1.blit_grid([
        "............",
        "............",
        ".....A......",
        ".....H......",
        "....AHA.....",
        "..AHHPHHA...",
        "....AHA.....",
        ".....H......",
        ".....A......",
        "............",
        "............",
        "............",
    ])

    f2 = Canvas(12, 12)
    f2.blit_grid([
        "............",
        ".....A......",
        ".....H......",
        "....AHA.....",
        "...AHHHA....",
        ".AHHPPHHHA..",
        "...AHHHA....",
        "....AHA.....",
        ".....H......",
        ".....A......",
        "............",
        "............",
    ])

    f3 = Canvas(12, 12)
    f3.blit_grid([
        "............",
        "............",
        "............",
        ".....A......",
        "...A...A....",
        ".....H......",
        "...A...A....",
        ".....A......",
        "............",
        "............",
        "............",
        "............",
    ])
    return assemble_strip([f0, f1, f2, f3])


def make_fx_firefly() -> Canvas:
    """2 frames (8x4 px): Tiny glowing firefly dot (Honey Glow / Amber Gold)."""
    f0 = Canvas(4, 4)
    f0.blit_grid([
        ".AA.",
        "AHHA",
        "AHHA",
        ".AA.",
    ])
    f1 = Canvas(4, 4)
    f1.blit_grid([
        "....",
        ".HA.",
        ".AA.",
        "....",
    ])
    return assemble_strip([f0, f1])


def make_fx_raindrop() -> Canvas:
    """1 frame (4x8 px): Subtle diagonal rain streak."""
    c = Canvas(4, 8)
    c.blit_grid([
        "...r",
        "..rw",
        "..w.",
        ".wW.",
        ".W..",
        "wW..",
        "W...",
        "....",
    ])
    return c


def make_fx_leaf() -> Canvas:
    """2 frames (12x6 px): Tiny drifting river leaf, tilted slightly between frames."""
    f0 = Canvas(6, 6)
    f0.blit_grid([
        "..KK..",
        ".KllK.",
        "KlLLgK",
        "KLLgK.",
        ".KKK..",
        "......",
    ])
    f1 = Canvas(6, 6)
    f1.blit_grid([
        "......",
        ".KKK..",
        "KllLK.",
        "KLLLgK",
        ".KggK.",
        "..KK..",
    ])
    return assemble_strip([f0, f1])


# =============================================================================
# G. MINIMAL PIXEL UI KIT
# =============================================================================

def make_ui_panel_9slice() -> Canvas:
    """24x24 px: Clean 3x3 grid (8x8 tiles) warm wooden frame + Cream Paper interior."""
    c = Canvas(24, 24)
    # Fill base interior cleanly with Cream Paper
    c.rect(1, 1, 22, 22, "cream_paper")

    # Subtle 1px Parchment Mid inner inset right inside wood border (x=6..17, y=6..17)
    c.hline(6, 6, 12, "parchment_mid")
    c.vline(6, 6, 12, "parchment_mid")
    c.hline(6, 17, 12, "parchment_mid")
    c.vline(17, 6, 12, "parchment_mid")

    # Warm wooden frame (thickness 4px: pixels 1..4 from each edge, inner dark line at 5)
    # Top edge
    c.hline(1, 1, 22, "oak_warm")
    c.hline(1, 2, 22, "cedar_base")
    c.hline(1, 3, 22, "cedar_base")
    c.hline(1, 4, 22, "bark_dark")
    c.hline(5, 5, 14, "ink_plum")

    # Bottom edge
    c.hline(1, 19, 22, "oak_warm")
    c.hline(1, 20, 22, "cedar_base")
    c.hline(1, 21, 22, "bark_dark")
    c.hline(1, 22, 22, "bark_dark")
    c.hline(5, 18, 14, "ink_plum")

    # Left edge
    c.vline(1, 1, 22, "oak_warm")
    c.vline(2, 2, 20, "cedar_base")
    c.vline(3, 2, 20, "cedar_base")
    c.vline(4, 4, 16, "bark_dark")
    c.vline(5, 5, 14, "ink_plum")

    # Right edge
    c.vline(19, 4, 16, "oak_warm")
    c.vline(20, 2, 20, "cedar_base")
    c.vline(21, 2, 20, "bark_dark")
    c.vline(22, 1, 22, "bark_dark")
    c.vline(18, 5, 14, "ink_plum")

    # Subtle wood grain pixels in corner tiles only (safe for 9-slice stretching!)
    # Corner rivets / joinery highlights
    for rx, ry in [(2, 2), (21, 2), (2, 21), (21, 21)]:
        c.put(rx, ry, "sand_highlight")
        c.put(rx + (1 if rx < 12 else -1), ry + (1 if ry < 12 else -1), "bark_dark")

    # Outer 1px Ink Plum border with cozy 1px rounded corners
    c.hline(1, 0, 22, "ink_plum")
    c.hline(1, 23, 22, "ink_plum")
    c.vline(0, 1, 22, "ink_plum")
    c.vline(23, 1, 22, "ink_plum")
    # Inner corner notches for rounded border feel
    for cx, cy in [(1, 1), (22, 1), (1, 22), (22, 22)]:
        c.put(cx, cy, "ink_plum")
    # Ensure 4 extreme corner pixels stay alpha=0
    for cx, cy in [(0, 0), (23, 0), (0, 23), (23, 23)]:
        c.put(cx, cy, (0, 0, 0, 0))

    return c


def make_ui_icons() -> Canvas:
    """8 frames (96x12 px): Play, Pause, Expand, Minimize, Fish Basket, Coin, Checkmark, Gear."""
    grids = [
        # [0] Play
        [
            "............",
            "..KK........",
            "..KPK.......",
            "..KLPK......",
            "..KLLPK.....",
            "..KLLLPK....",
            "..KLLLPK....",
            "..KLLpK.....",
            "..KLpK......",
            "..KpK.......",
            "..KK........",
            "............",
        ],
        # [1] Pause
        [
            "............",
            ".KKKK..KKKK.",
            ".KPPK..KPPK.",
            ".KPPK..KPPK.",
            ".KPPK..KPPK.",
            ".KPPK..KPPK.",
            ".KPPK..KPPK.",
            ".KppK..KppK.",
            ".KppK..KppK.",
            ".KppK..KppK.",
            ".KKKK..KKKK.",
            "............",
        ],
        # [2] Expand (diagonal expand corners)
        [
            "............",
            ".KKKKK......",
            ".KAAAK......",
            ".KAPPK......",
            ".KAPKK......",
            ".KKKK...KK..",
            ".......KPK..",
            "......KKPK..",
            ".....KppPK..",
            ".....KpppK..",
            ".....KKKKK..",
            "............",
        ],
        # [3] Minimize (clean dash bar)
        [
            "............",
            "............",
            "............",
            "............",
            ".KKKKKKKKKK.",
            ".KPPPPPPPPK.",
            ".KppppppppK.",
            ".KKKKKKKKKK.",
            "............",
            "............",
            "............",
            "............",
        ],
        # [4] Fish Basket (cute woven basket with coral fish tail peeking out)
        [
            "....KKKK....",
            "...KOOOK....",
            "..KO.KK.K...",
            ".KKKfKKfKK..",
            ".KOOOffOOK..",
            ".KCCCCCCCK..",
            ".KOCOCOCOK..",
            ".KCCCCCCCK..",
            "..KOCOCOK...",
            "..KBBBBBK...",
            "...KKKKK....",
            "............",
        ],
        # [5] Coin (gleaming gold coin)
        [
            "............",
            "...KKKKKK...",
            "..KHHAAAAK..",
            ".KHHAAAAOOK.",
            ".KHAAHHAAOK.",
            ".KAAAHHAAOK.",
            ".KAAAHHAAOK.",
            ".KAAAOAAAOK.",
            ".KOOAAAAOOK.",
            "..KOOOOOOK..",
            "...KKKKKK...",
            "............",
        ],
        # [6] Checkmark (bold sage check)
        [
            "............",
            ".........KK.",
            "........KlK.",
            ".......KlLK.",
            ".KK...KlLK..",
            "KlLK.KlLK...",
            ".KlLKlLK....",
            "..KlLLK.....",
            "...KGLK.....",
            "....KK......",
            "............",
            "............",
        ],
        # [7] Gear (symmetrical 8-tooth pixel gear)
        [
            "....KKKK....",
            ".KK.KPPK.KK.",
            ".KPKKPPKKPK.",
            "..KPPPPPPK..",
            "KKPPPKKPPPKK",
            "KPPPK..KPPPK",
            "KpppK..KpppK",
            "KKpppKKpppKK",
            "..KppppppK..",
            ".KpKKppKKpK.",
            ".KK.KppK.KK.",
            "....KKKK....",
        ],
        # [8] Pin Unpinned (tilted 45-deg cream pushpin — Auto-Hide ON)
        [
            "......KKK...",
            ".....KPPPK..",
            "......KPPK..",
            "....KKPPpKK.",
            "...KPPPPppK.",
            "....KKKppK..",
            "....KMK.KK..",
            "...KMK......",
            "..KMK.......",
            "..KK........",
            "............",
            "............",
        ],
        # [9] Pin Pinned (upright locked golden pushpin — Pinned / Auto-Hide OFF)
        [
            "...KKKKKK...",
            "..KHHAAAAK..",
            "...KAAAAK...",
            "...KAAOOK...",
            "..KKAAAAKK..",
            ".KHHAAAAOOK.",
            "..KKKKKKKK..",
            ".....KMK....",
            ".....KMK....",
            ".....KMK....",
            "......K.....",
            "............",
        ],
        # [10] World Compass (cozy golden & river-blue compass icon for WORLD tab)
        [
            "...KKKKKK...",
            "..KAAAAAAK..",
            ".KAAwWWwAAK.",
            ".KAwWTTWwAK.",
            ".KAWTTTTWAK.",
            ".KAWWPPWWAK.",
            ".KAWrrrrWAK.",
            ".KAwrRRrwAK.",
            ".KAAwrrwAAK.",
            "..KAAAAAAK..",
            "...KKKKKK...",
            "............",
        ],
        # [11] Audio ON (warm speaker cone + glowing golden/cream sound waves)
        [
            "............",
            ".....KK.....",
            "....KPK.H...",
            "..KKPPK..H..",
            ".KPPPPK.H.H.",
            ".KPPPPK.A.H.",
            ".KPPPPK.H.H.",
            "..KKppK..H..",
            "....KpK.H...",
            ".....KK.....",
            "............",
            "............",
        ],
        # [12] Audio OFF / Muted (muted speaker cone + warm coral-red X)
        [
            "............",
            ".....KK.....",
            "....KpK.....",
            "..KKppK.f.f.",
            ".KppppK..f..",
            ".KppppK.f.f.",
            ".KppppK.....",
            "..KKppK.....",
            "....KpK.....",
            ".....KK.....",
            "............",
            "............",
        ],
    ]
    frames: List[Canvas] = []
    for g in grids:
        c = Canvas(12, 12)
        c.blit_grid(g)
        frames.append(c)
    return assemble_strip(frames)


# =============================================================================
# H. REUSABLE ATMOSPHERIC MIST ASSETS (Strict Cozy Riverbank 24, Hard Alpha)
# Encodes 4 smooth density tiers using palette colors:
#   denim_cozy (soft veil) -> river_shallow (mid) -> water_foam (dense) -> cream_paper (core)
# =============================================================================

def make_fx_mist_bank_tall() -> Canvas:
    """2 frames (152x30 px): Wide billowing valley/mountain mist bank for far depth planes."""
    import math

    w, h = 76, 30
    frames: List[Canvas] = []
    for phase in (0, 1):
        c = Canvas(w, h)
        s = 2.5 if phase == 1 else 0.0
        lobes = [
            (14.0 + s, 19.0, 13.0, 7.5),
            (27.0 + s * 0.6, 14.0, 16.0, 9.8),
            (43.0 - s * 0.7, 12.0, 17.5, 10.5),
            (58.0 - s, 16.0, 14.5, 8.2),
            (38.0, 21.0, 31.0, 7.8),
        ]
        for y in range(h):
            wave = math.sin(y * 0.75 + phase * 1.4) * 0.07
            for x in range(w):
                d = 0.0
                for cx, cy, rx, ry in lobes:
                    dx = (x - cx) / rx
                    dy = (y - cy) / ry
                    v = 1.0 - (dx * dx + dy * dy)
                    if v > 0.0:
                        d += v * 0.88
                edge_x = min(x, w - 1 - x) / (10.0 + math.sin(y * 0.6) * 2.5)
                if edge_x < 1.0:
                    d *= max(0.0, edge_x)
                if y > h - 6:
                    d *= (h - y) / 6.0
                d += wave
                if d <= 0.16:
                    continue
                v_pos = y / float(h)
                if d > 1.05 and v_pos < 0.52:
                    c.put(x, y, "cream_paper")
                elif d > 0.66:
                    c.put(x, y, "water_foam")
                elif d > 0.38:
                    c.put(x, y, "river_shallow")
                else:
                    c.put(x, y, "denim_cozy")
        frames.append(c)
    return assemble_strip(frames)


def make_fx_mist_bank_low() -> Canvas:
    """2 frames (176x20 px): Layered river-corridor & forest-depth rolling fog sheet."""
    import math

    w, h = 88, 20
    frames: List[Canvas] = []
    for phase in (0, 1):
        c = Canvas(w, h)
        s = 3.0 if phase == 1 else 0.0
        lobes = [
            (16.0 + s, 11.0, 16.0, 5.8),
            (35.0 - s * 0.5, 9.0, 20.0, 6.8),
            (55.0 + s * 0.6, 10.0, 20.0, 6.4),
            (72.0 - s, 12.0, 14.0, 5.2),
            (44.0, 13.0, 38.0, 5.0),
        ]
        for y in range(h):
            band = math.sin(y * 1.05 + phase * 1.2) * 0.09
            for x in range(w):
                d = 0.0
                for cx, cy, rx, ry in lobes:
                    dx = (x - cx) / rx
                    dy = (y - cy) / ry
                    v = 1.0 - (dx * dx + dy * dy)
                    if v > 0.0:
                        d += v * 0.85
                edge_x = min(x, w - 1 - x) / (12.0 + math.cos(y * 0.7) * 3.0)
                if edge_x < 1.0:
                    d *= max(0.0, edge_x)
                if y > h - 5:
                    d *= (h - y) / 5.0
                d += band
                if d <= 0.16:
                    continue
                v_pos = y / float(h)
                if d > 0.80 and 0.18 < v_pos < 0.72:
                    c.put(x, y, "water_foam")
                elif d > 0.42:
                    c.put(x, y, "river_shallow")
                else:
                    c.put(x, y, "denim_cozy")
        frames.append(c)
    return assemble_strip(frames)


def make_fx_mist_wisp_near() -> Canvas:
    """2 frames (104x14 px): Silky low-lying foreground mist ribbon for water & pier pilings."""
    import math

    w, h = 52, 14
    frames: List[Canvas] = []
    for phase in (0, 1):
        c = Canvas(w, h)
        s = 2.5 if phase == 1 else 0.0
        lobes = [
            (14.0 + s, 7.0, 13.0, 3.6),
            (27.0 - s * 0.5, 6.0, 16.0, 4.4),
            (39.0 + s * 0.5, 8.0, 12.0, 3.4),
            (26.0, 8.0, 22.0, 3.2),
        ]
        for y in range(h):
            band = math.sin(y * 1.25 + phase * 1.5) * 0.10
            for x in range(w):
                d = 0.0
                for cx, cy, rx, ry in lobes:
                    dx = (x - cx) / rx
                    dy = (y - cy) / ry
                    v = 1.0 - (dx * dx + dy * dy)
                    if v > 0.0:
                        d += v * 0.78
                edge_x = min(x, w - 1 - x) / 9.0
                if edge_x < 1.0:
                    d *= max(0.0, edge_x)
                d += band
                if d <= 0.18:
                    continue
                if d > 0.76:
                    c.put(x, y, "water_foam")
                elif d > 0.42:
                    c.put(x, y, "river_shallow")
                else:
                    c.put(x, y, "denim_cozy")
        frames.append(c)
    return assemble_strip(frames)

