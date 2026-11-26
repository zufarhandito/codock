"""Master generator for all 54 Codock modular pixel art PNG assets."""

from __future__ import annotations
from pathlib import Path
import sys

SCRIPT_DIR = Path(__file__).resolve().parent
ROOT_DIR = SCRIPT_DIR.parent
ASSETS_DIR = ROOT_DIR / "assets"
sys.path.insert(0, str(SCRIPT_DIR))

from art_char import (
    make_char_angler_idle,
    make_char_angler_cast,
    make_char_angler_reel,
    make_char_angler_catch,
    make_char_angler_break,
)
from art_fish_props import (
    make_fish_carp,
    make_fish_catfish,
    make_fish_snakehead,
    make_fish_koi,
    make_fish_golden_carp,
    make_fish_loach,
    make_fish_bluegill,
    make_fish_trout,
    make_fish_eel,
    make_fish_arowana,
    make_fish_turtle,
    make_fish_spirit_koi,
    make_prop_bobber,
    make_prop_lantern,
    make_bait_worm,
    make_bait_star,
    make_bait_moss,
    make_bait_firefly,
    make_loot_bottle,
    make_vfx_splash,
    make_vfx_alert,
    make_vfx_sparkle,
    make_fx_firefly,
    make_fx_raindrop,
    make_fx_leaf,
    make_fx_mist_bank_tall,
    make_fx_mist_bank_low,
    make_fx_mist_wisp_near,
    make_ui_panel_9slice,
    make_ui_icons,
)
from art_scenery import (
    make_boat_starter_bob,
    make_boat_cedar_bob,
    make_boat_lantern_bob,
    make_scenery_river_mountains,
    make_scenery_river_bg,
    make_scenery_river_water,
    make_scenery_river_dock,
)
from art_foliage import (
    make_scenery_tree_cozy,
    make_scenery_tree_pine,
    make_scenery_bush_lush,
    make_scenery_bamboo,
    make_scenery_reeds,
    make_scenery_rock_mossy,
    make_scenery_sky_celestials,
    make_scenery_sky_cloud,
    make_scenery_mini_pine,
    make_scenery_hanging_vines,
    make_prop_mini_rock,
    make_prop_mini_tuft,
    make_prop_mini_dock,
    make_fx_fish_jump,
    make_fx_frog,
)
from art_rods import (
    make_rod_twig,
    make_rod_wooden,
    make_rod_bamboo,
    make_rod_cedar,
    make_rod_spirit,
)
from art_crafting import (
    make_mat_driftwood,
    make_mat_river_moss,
    make_mat_glow_pebble,
    make_mat_river_pearl,
    make_mat_golden_scale,
    make_charm_frog_bell,
    make_charm_raindrop,
    make_charm_golden_lure,
    make_hat_straw,
    make_hat_rainhood,
    make_hat_bamboo,
    make_hat_beanie,
    make_bobber_duck,
    make_bobber_lotus,
    make_bobber_lantern,
    make_decor_coffee,
    make_decor_bonsai,
    make_decor_windchime,
)
from art_bamboo_gorge import (
    make_fish_bamboo_minnow,
    make_fish_jade_goby,
    make_fish_mist_loach,
    make_fish_emerald_perch,
    make_fish_gorge_crab,
    make_fish_bamboo_eel,
    make_fish_cloud_koi,
    make_fish_mist_dragon,
    make_scenery_bamboo_cliffs,
    make_scenery_bamboo_bg,
    make_scenery_bamboo_dock,
    make_prop_bamboo_mini_dock,
    make_scenery_mini_bamboo,
)


ASSET_BUILDERS = {
    # A. Character (rod-free modular sprites)
    "sprites/char/char_angler_idle_32x32.png": make_char_angler_idle,
    "sprites/char/char_angler_cast_32x32.png": make_char_angler_cast,
    "sprites/char/char_angler_reel_32x32.png": make_char_angler_reel,
    "sprites/char/char_angler_catch_32x32.png": make_char_angler_catch,
    "sprites/char/char_angler_break_32x32.png": make_char_angler_break,
    # A2. Modular Separated Rods (20f = 4 idle + 4 cast + 4 reel + 4 catch + 4 break)
    "sprites/rods/rod_twig_32x32.png": make_rod_twig,
    "sprites/rods/rod_wooden_32x32.png": make_rod_wooden,
    "sprites/rods/rod_bamboo_32x32.png": make_rod_bamboo,
    "sprites/rods/rod_cedar_32x32.png": make_rod_cedar,
    "sprites/rods/rod_spirit_32x32.png": make_rod_spirit,
    # B. Fish (12 Riverbank + 8 Bamboo Mist Gorge = 20 species)
    "sprites/fish/fish_carp_16x16.png": make_fish_carp,
    "sprites/fish/fish_catfish_16x16.png": make_fish_catfish,
    "sprites/fish/fish_snakehead_16x16.png": make_fish_snakehead,
    "sprites/fish/fish_koi_16x16.png": make_fish_koi,
    "sprites/fish/fish_golden_carp_16x16.png": make_fish_golden_carp,
    "sprites/fish/fish_loach_16x16.png": make_fish_loach,
    "sprites/fish/fish_bluegill_16x16.png": make_fish_bluegill,
    "sprites/fish/fish_trout_16x16.png": make_fish_trout,
    "sprites/fish/fish_eel_16x16.png": make_fish_eel,
    "sprites/fish/fish_arowana_16x16.png": make_fish_arowana,
    "sprites/fish/fish_turtle_16x16.png": make_fish_turtle,
    "sprites/fish/fish_spirit_koi_16x16.png": make_fish_spirit_koi,
    "sprites/fish/fish_bamboo_minnow_16x16.png": make_fish_bamboo_minnow,
    "sprites/fish/fish_jade_goby_16x16.png": make_fish_jade_goby,
    "sprites/fish/fish_mist_loach_16x16.png": make_fish_mist_loach,
    "sprites/fish/fish_emerald_perch_16x16.png": make_fish_emerald_perch,
    "sprites/fish/fish_gorge_crab_16x16.png": make_fish_gorge_crab,
    "sprites/fish/fish_bamboo_eel_16x16.png": make_fish_bamboo_eel,
    "sprites/fish/fish_cloud_koi_16x16.png": make_fish_cloud_koi,
    "sprites/fish/fish_mist_dragon_16x16.png": make_fish_mist_dragon,
    # C. Boats (Lv.1..3)
    "sprites/boats/boat_starter_bob_48x24.png": make_boat_starter_bob,
    "sprites/boats/boat_cedar_bob_48x24.png": make_boat_cedar_bob,
    "sprites/boats/boat_lantern_bob_48x24.png": make_boat_lantern_bob,
    # D. Modular Scenery & Animated Foliage
    "sprites/scenery/scenery_river_mountains_180x44.png": make_scenery_river_mountains,
    "sprites/scenery/scenery_river_bg_180x90.png": make_scenery_river_bg,
    "sprites/scenery/scenery_river_water_180x32.png": make_scenery_river_water,
    "sprites/scenery/scenery_river_dock_64x48.png": make_scenery_river_dock,
    "sprites/scenery/scenery_bamboo_cliffs_180x44.png": make_scenery_bamboo_cliffs,
    "sprites/scenery/scenery_bamboo_bg_180x90.png": make_scenery_bamboo_bg,
    "sprites/scenery/scenery_bamboo_dock_64x48.png": make_scenery_bamboo_dock,
    "sprites/scenery/scenery_tree_cozy_32x40.png": make_scenery_tree_cozy,
    "sprites/scenery/scenery_tree_pine_28x44.png": make_scenery_tree_pine,
    "sprites/scenery/scenery_bush_lush_24x16.png": make_scenery_bush_lush,
    "sprites/scenery/scenery_bamboo_24x44.png": make_scenery_bamboo,
    "sprites/scenery/scenery_reeds_16x24.png": make_scenery_reeds,
    "sprites/scenery/scenery_rock_mossy_20x16.png": make_scenery_rock_mossy,
    "sprites/scenery/scenery_sky_celestials_24x24.png": make_scenery_sky_celestials,
    "sprites/scenery/scenery_sky_cloud_24x12.png": make_scenery_sky_cloud,
    "sprites/scenery/scenery_mini_pine_16x22.png": make_scenery_mini_pine,
    "sprites/scenery/scenery_mini_bamboo_16x22.png": make_scenery_mini_bamboo,
    "sprites/scenery/scenery_hanging_vines_24x10.png": make_scenery_hanging_vines,
    # E. Props & Bait
    "sprites/props/prop_bobber_8x8.png": make_prop_bobber,
    "sprites/props/prop_lantern_16x16.png": make_prop_lantern,
    "sprites/props/prop_mini_rock_16x12.png": make_prop_mini_rock,
    "sprites/props/prop_mini_tuft_16x12.png": make_prop_mini_tuft,
    "sprites/props/prop_mini_dock_54x16.png": make_prop_mini_dock,
    "sprites/props/prop_bamboo_mini_dock_54x16.png": make_prop_bamboo_mini_dock,
    "sprites/props/bait_worm_16x16.png": make_bait_worm,
    "sprites/props/bait_star_16x16.png": make_bait_star,
    "sprites/props/bait_moss_16x16.png": make_bait_moss,
    "sprites/props/bait_firefly_16x16.png": make_bait_firefly,
    "sprites/props/loot_bottle_16x16.png": make_loot_bottle,
    # E2. Phase 4 Crafting Materials, Charms & Custom Diorama Cosmetics
    "sprites/items/mat_driftwood_16x16.png": make_mat_driftwood,
    "sprites/items/mat_river_moss_16x16.png": make_mat_river_moss,
    "sprites/items/mat_glow_pebble_16x16.png": make_mat_glow_pebble,
    "sprites/items/mat_river_pearl_16x16.png": make_mat_river_pearl,
    "sprites/items/mat_golden_scale_16x16.png": make_mat_golden_scale,
    "sprites/items/charm_frog_bell_16x16.png": make_charm_frog_bell,
    "sprites/items/charm_raindrop_16x16.png": make_charm_raindrop,
    "sprites/items/charm_golden_lure_16x16.png": make_charm_golden_lure,
    "sprites/props/hat_straw_16x16.png": make_hat_straw,
    "sprites/props/hat_rainhood_16x16.png": make_hat_rainhood,
    "sprites/props/hat_bamboo_16x16.png": make_hat_bamboo,
    "sprites/props/hat_beanie_16x16.png": make_hat_beanie,
    "sprites/props/bobber_duck_12x12.png": make_bobber_duck,
    "sprites/props/bobber_lotus_12x12.png": make_bobber_lotus,
    "sprites/props/bobber_lantern_12x12.png": make_bobber_lantern,
    "sprites/props/decor_coffee_16x16.png": make_decor_coffee,
    "sprites/props/decor_bonsai_16x16.png": make_decor_bonsai,
    "sprites/props/decor_windchime_16x16.png": make_decor_windchime,
    # F. VFX & Ambient Wildlife & Reusable Atmospheric Mist
    "sprites/vfx/vfx_splash_16x16.png": make_vfx_splash,
    "sprites/vfx/vfx_alert_8x12.png": make_vfx_alert,
    "sprites/vfx/vfx_sparkle_12x12.png": make_vfx_sparkle,
    "sprites/vfx/fx_firefly_4x4.png": make_fx_firefly,
    "sprites/vfx/fx_raindrop_4x8.png": make_fx_raindrop,
    "sprites/vfx/fx_leaf_6x6.png": make_fx_leaf,
    "sprites/vfx/fx_fish_jump_16x16.png": make_fx_fish_jump,
    "sprites/vfx/fx_frog_16x16.png": make_fx_frog,
    "sprites/vfx/fx_mist_bank_tall_76x30.png": make_fx_mist_bank_tall,
    "sprites/vfx/fx_mist_bank_low_88x20.png": make_fx_mist_bank_low,
    "sprites/vfx/fx_mist_wisp_near_52x14.png": make_fx_mist_wisp_near,
    # G. UI Kit
    "ui/ui_panel_9slice_24x24.png": make_ui_panel_9slice,
    "ui/ui_icons_12x12.png": make_ui_icons,
}


def main() -> None:
    print(f"Generating {len(ASSET_BUILDERS)} Codock MVP pixel art assets...")
    for rel_path, builder in ASSET_BUILDERS.items():
        canvas = builder()
        out_path = ASSETS_DIR / rel_path
        canvas.save(out_path)
        print(f"  [OK] {rel_path} ({canvas.w}x{canvas.h})")
    print(f"Done generating all {len(ASSET_BUILDERS)} assets.")


if __name__ == "__main__":
    main()
