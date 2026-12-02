"""Automated QA validator for all 54 Codock modular pixel art assets."""

from __future__ import annotations
import json
import sys
from pathlib import Path
from typing import Dict, Set, Tuple
from PIL import Image

ROOT_DIR = Path(__file__).resolve().parent.parent
ASSETS_DIR = ROOT_DIR / "assets"
MANIFEST_PATH = ASSETS_DIR / "assets_manifest.json"
PALETTE_PATH = ASSETS_DIR / "palette" / "cozy_riverbank_24.hex"

EXPECTED_SPECS: Dict[str, Tuple[int, int]] = {
    "sprites/char/char_angler_idle_32x32.png": (128, 32),
    "sprites/char/char_angler_cast_32x32.png": (128, 32),
    "sprites/char/char_angler_reel_32x32.png": (128, 32),
    "sprites/char/char_angler_catch_32x32.png": (128, 32),
    "sprites/char/char_angler_break_32x32.png": (128, 32),
    "sprites/rods/rod_twig_32x32.png": (640, 32),
    "sprites/rods/rod_wooden_32x32.png": (640, 32),
    "sprites/rods/rod_bamboo_32x32.png": (640, 32),
    "sprites/rods/rod_cedar_32x32.png": (640, 32),
    "sprites/rods/rod_spirit_32x32.png": (640, 32),
    "sprites/fish/fish_carp_16x16.png": (16, 16),
    "sprites/fish/fish_catfish_16x16.png": (16, 16),
    "sprites/fish/fish_snakehead_16x16.png": (16, 16),
    "sprites/fish/fish_koi_16x16.png": (16, 16),
    "sprites/fish/fish_golden_carp_16x16.png": (16, 16),
    "sprites/fish/fish_loach_16x16.png": (16, 16),
    "sprites/fish/fish_bluegill_16x16.png": (16, 16),
    "sprites/fish/fish_trout_16x16.png": (16, 16),
    "sprites/fish/fish_eel_16x16.png": (16, 16),
    "sprites/fish/fish_arowana_16x16.png": (16, 16),
    "sprites/fish/fish_turtle_16x16.png": (16, 16),
    "sprites/fish/fish_spirit_koi_16x16.png": (16, 16),
    "sprites/fish/fish_bamboo_minnow_16x16.png": (16, 16),
    "sprites/fish/fish_jade_goby_16x16.png": (16, 16),
    "sprites/fish/fish_mist_loach_16x16.png": (16, 16),
    "sprites/fish/fish_emerald_perch_16x16.png": (16, 16),
    "sprites/fish/fish_gorge_crab_16x16.png": (16, 16),
    "sprites/fish/fish_bamboo_eel_16x16.png": (16, 16),
    "sprites/fish/fish_cloud_koi_16x16.png": (16, 16),
    "sprites/fish/fish_mist_dragon_16x16.png": (16, 16),
    "sprites/fish/fish_clownfish_16x16.png": (16, 16),
    "sprites/fish/fish_blue_tang_16x16.png": (16, 16),
    "sprites/fish/fish_reef_crab_16x16.png": (16, 16),
    "sprites/fish/fish_butterflyfish_16x16.png": (16, 16),
    "sprites/fish/fish_reef_squid_16x16.png": (16, 16),
    "sprites/fish/fish_seahorse_16x16.png": (16, 16),
    "sprites/fish/fish_lionfish_16x16.png": (16, 16),
    "sprites/fish/fish_pearl_manta_16x16.png": (16, 16),
    "sprites/boats/boat_starter_bob_48x24.png": (96, 24),
    "sprites/boats/boat_cedar_bob_48x24.png": (96, 24),
    "sprites/boats/boat_lantern_bob_48x24.png": (96, 24),
    "sprites/scenery/scenery_river_mountains_180x44.png": (180, 44),
    "sprites/scenery/scenery_river_bg_180x90.png": (180, 90),
    "sprites/scenery/scenery_river_water_180x32.png": (720, 32),
    "sprites/scenery/scenery_river_dock_64x48.png": (64, 48),
    "sprites/scenery/scenery_bamboo_cliffs_180x44.png": (180, 44),
    "sprites/scenery/scenery_bamboo_bg_180x90.png": (180, 90),
    "sprites/scenery/scenery_bamboo_dock_64x48.png": (64, 48),
    "sprites/scenery/scenery_coral_islet_180x44.png": (180, 44),
    "sprites/scenery/scenery_coral_bg_180x90.png": (180, 90),
    "sprites/scenery/scenery_palm_tree_48x44.png": (96, 44),
    "sprites/scenery/scenery_mini_palm_16x22.png": (32, 22),
    "sprites/scenery/scenery_coral_bush_24x16.png": (48, 16),
    "sprites/scenery/scenery_coral_cluster_20x16.png": (20, 16),
    "sprites/scenery/scenery_waterfall_cliff_44x38.png": (176, 38),
    "sprites/scenery/scenery_bamboo_grove_back_48x54.png": (48, 54),
    "sprites/scenery/scenery_bamboo_tall_24x56.png": (96, 56),
    "sprites/scenery/scenery_bamboo_frame_16x78.png": (32, 78),
    "sprites/scenery/scenery_bamboo_leaning_16x40.png": (32, 40),
    "sprites/scenery/scenery_jade_stream_76x32.png": (304, 32),
    "sprites/scenery/scenery_rock_headland_68x40.png": (68, 40),
    "sprites/scenery/scenery_rock_bank_left_28x18.png": (28, 18),
    "sprites/scenery/scenery_fern_clump_16x12.png": (32, 12),
    "sprites/scenery/scenery_grass_undergrowth_24x12.png": (48, 12),
    "sprites/scenery/scenery_lily_pad_20x10.png": (40, 10),
    "sprites/scenery/scenery_bamboo_shoot_12x10.png": (12, 10),
    "sprites/scenery/scenery_tree_cozy_32x40.png": (128, 40),
    "sprites/scenery/scenery_tree_pine_28x44.png": (112, 44),
    "sprites/scenery/scenery_bush_lush_24x16.png": (48, 16),
    "sprites/scenery/scenery_bamboo_24x44.png": (96, 44),
    "sprites/scenery/scenery_reeds_16x24.png": (64, 24),
    "sprites/scenery/scenery_rock_mossy_20x16.png": (20, 16),
    "sprites/scenery/scenery_sky_celestials_24x24.png": (96, 24),
    "sprites/scenery/scenery_sky_cloud_24x12.png": (48, 12),
    "sprites/scenery/scenery_mini_pine_16x22.png": (32, 22),
    "sprites/scenery/scenery_mini_bamboo_16x22.png": (32, 22),
    "sprites/scenery/scenery_hanging_vines_24x10.png": (48, 10),
    "sprites/scenery/scenery_world_map_340x99.png": (340, 99),
    "sprites/props/prop_bobber_8x8.png": (16, 8),
    "sprites/props/prop_lantern_16x16.png": (48, 16),
    "sprites/props/prop_stone_toro_16x22.png": (48, 22),
    "sprites/props/prop_beach_lantern_16x22.png": (48, 22),
    "sprites/props/prop_mini_rock_16x12.png": (16, 12),
    "sprites/props/prop_mini_tuft_16x12.png": (32, 12),
    "sprites/props/prop_mini_dock_54x16.png": (54, 16),
    "sprites/props/prop_bamboo_mini_dock_54x16.png": (54, 16),
    "sprites/props/prop_coral_mini_dock_54x16.png": (54, 16),
    "sprites/props/bait_worm_16x16.png": (16, 16),
    "sprites/props/bait_star_16x16.png": (16, 16),
    "sprites/props/bait_moss_16x16.png": (16, 16),
    "sprites/props/bait_firefly_16x16.png": (16, 16),
    "sprites/props/loot_bottle_16x16.png": (16, 16),
    "sprites/items/mat_driftwood_16x16.png": (16, 16),
    "sprites/items/mat_river_moss_16x16.png": (16, 16),
    "sprites/items/mat_glow_pebble_16x16.png": (16, 16),
    "sprites/items/mat_river_pearl_16x16.png": (16, 16),
    "sprites/items/mat_golden_scale_16x16.png": (16, 16),
    "sprites/items/charm_frog_bell_16x16.png": (16, 16),
    "sprites/items/charm_raindrop_16x16.png": (16, 16),
    "sprites/items/charm_golden_lure_16x16.png": (16, 16),
    "sprites/props/hat_straw_16x16.png": (16, 16),
    "sprites/props/hat_rainhood_16x16.png": (16, 16),
    "sprites/props/hat_bamboo_16x16.png": (16, 16),
    "sprites/props/hat_beanie_16x16.png": (16, 16),
    "sprites/props/hat_cap_16x16.png": (16, 16),
    "sprites/props/hat_sunhat_16x16.png": (16, 16),
    "sprites/props/hat_keeper_crown_16x16.png": (16, 16),
    "sprites/props/bobber_duck_12x12.png": (24, 12),
    "sprites/props/bobber_lotus_12x12.png": (24, 12),
    "sprites/props/bobber_lantern_12x12.png": (24, 12),
    "sprites/props/bobber_lily_12x12.png": (24, 12),
    "sprites/props/bobber_shell_12x12.png": (24, 12),
    "sprites/props/decor_coffee_16x16.png": (32, 16),
    "sprites/props/decor_bonsai_16x16.png": (32, 16),
    "sprites/props/decor_windchime_16x16.png": (32, 16),
    "sprites/props/decor_teapot_16x16.png": (32, 16),
    "sprites/props/decor_maple_lamp_16x16.png": (32, 16),
    "sprites/vfx/vfx_splash_16x16.png": (64, 16),
    "sprites/vfx/vfx_alert_8x12.png": (16, 12),
    "sprites/vfx/vfx_sparkle_12x12.png": (48, 12),
    "sprites/vfx/fx_firefly_4x4.png": (8, 4),
    "sprites/vfx/fx_raindrop_4x8.png": (4, 8),
    "sprites/vfx/fx_leaf_6x6.png": (12, 6),
    "sprites/vfx/fx_fish_jump_16x16.png": (96, 16),
    "sprites/vfx/fx_frog_16x16.png": (96, 16),
    "sprites/vfx/fx_mist_bank_tall_76x30.png": (152, 30),
    "sprites/vfx/fx_mist_bank_low_88x20.png": (176, 20),
    "sprites/vfx/fx_mist_wisp_near_52x14.png": (104, 14),
    "ui/ui_panel_9slice_24x24.png": (24, 24),
    "ui/ui_icons_12x12.png": (156, 12),
    # Biome 4: Maple Vale (17 assets)
    "sprites/fish/fish_maple_minnow_16x16.png": (16, 16),
    "sprites/fish/fish_copper_loach_16x16.png": (16, 16),
    "sprites/fish/fish_amber_bitterling_16x16.png": (16, 16),
    "sprites/fish/fish_autumn_crayfish_16x16.png": (16, 16),
    "sprites/fish/fish_crimson_perch_16x16.png": (16, 16),
    "sprites/fish/fish_golden_medaka_16x16.png": (16, 16),
    "sprites/fish/fish_harvest_salmon_16x16.png": (16, 16),
    "sprites/fish/fish_ember_koi_16x16.png": (16, 16),
    "sprites/vfx/wildlife_autumn_deer_20x20.png": (80, 20),
    "sprites/vfx/wildlife_autumn_fox_16x12.png": (64, 12),
    "sprites/vfx/wildlife_autumn_duck_12x10.png": (48, 10),
    "sprites/scenery/scenery_maple_vale_bg_180x135.png": (180, 135),
    "sprites/scenery/scenery_maple_vale_fg_180x135.png": (180, 135),
    "sprites/props/prop_campfire_16x16.png": (64, 16),
    "sprites/scenery/scenery_mini_maple_16x22.png": (32, 22),
    "sprites/scenery/scenery_autumn_bush_24x16.png": (48, 16),
    "sprites/props/prop_autumn_mini_dock_54x16.png": (54, 16),
    # Biome 5: Frostpine Valley (20 assets)
    "sprites/fish/fish_ice_minnow_16x16.png": (16, 16),
    "sprites/fish/fish_snow_smelt_16x16.png": (16, 16),
    "sprites/fish/fish_frost_dace_16x16.png": (16, 16),
    "sprites/fish/fish_glacier_crayfish_16x16.png": (16, 16),
    "sprites/fish/fish_alpine_char_16x16.png": (16, 16),
    "sprites/fish/fish_winter_grayling_16x16.png": (16, 16),
    "sprites/fish/fish_aurora_trout_16x16.png": (16, 16),
    "sprites/fish/fish_celestial_sturgeon_16x16.png": (16, 16),
    "sprites/vfx/wildlife_snow_capybara_20x16.png": (80, 16),
    "sprites/vfx/wildlife_shima_enaga_14x12.png": (56, 12),
    "sprites/vfx/wildlife_winter_duck_12x10.png": (48, 10),
    "sprites/scenery/scenery_frostpine_far_180x135.png": (180, 135),
    "sprites/scenery/scenery_frostpine_trees_180x135.png": (180, 135),
    "sprites/scenery/scenery_frostpine_mid_180x135.png": (180, 135),
    "sprites/scenery/scenery_frostpine_hero_180x135.png": (180, 135),
    "sprites/scenery/scenery_frostpine_fg_180x135.png": (180, 135),
    "sprites/scenery/scenery_mini_frostpine_16x22.png": (32, 22),
    "sprites/scenery/scenery_snow_bush_24x16.png": (48, 16),
    "sprites/props/prop_frost_mini_dock_54x16.png": (54, 16),
    "sprites/props/decor_yuzu_tub_16x16.png": (32, 16),
}


def load_palette(path: Path) -> Set[Tuple[int, int, int]]:
    colors: Set[Tuple[int, int, int]] = set()
    for line in path.read_text(encoding="utf-8").splitlines():
        h = line.strip().lstrip("#")
        if not h:
            continue
        assert len(h) == 6, f"Invalid hex entry: {h}"
        colors.add((int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16)))
    assert len(colors) == 24, f"Expected 24 palette colors, found {len(colors)}"
    return colors


def main() -> int:
    errors: list[str] = []

    if not PALETTE_PATH.exists():
        print(f"[FAIL] Missing palette file: {PALETTE_PATH}")
        return 1
    palette = load_palette(PALETTE_PATH)

    if not MANIFEST_PATH.exists():
        print(f"[FAIL] Missing manifest file: {MANIFEST_PATH}")
        return 1
    manifest = json.loads(MANIFEST_PATH.read_text(encoding="utf-8"))
    manifest_sprites = manifest.get("sprites", {})
    if len(manifest_sprites) != len(EXPECTED_SPECS):
        errors.append(f"Manifest has {len(manifest_sprites)} sprites, expected {len(EXPECTED_SPECS)}")

    # Cross-check manifest paths & dimensions against expected specs
    for sprite_id, meta in manifest_sprites.items():
        rel = meta["path"]
        exp_w = meta["frame_width"] * meta["frames"]
        exp_h = meta["frame_height"]
        if rel not in EXPECTED_SPECS:
            errors.append(f"Manifest sprite '{sprite_id}' path '{rel}' not in expected specs")
        elif EXPECTED_SPECS[rel] != (exp_w, exp_h):
            errors.append(
                f"Manifest mismatch for '{sprite_id}': manifest says {exp_w}x{exp_h}, expected {EXPECTED_SPECS[rel]}"
            )

    # Check every PNG file in assets/ is accounted for
    found_pngs = {
        p.relative_to(ASSETS_DIR).as_posix()
        for p in ASSETS_DIR.rglob("*.png")
    }
    extra = found_pngs - set(EXPECTED_SPECS.keys())
    if extra:
        errors.append(f"Unexpected extra PNG files in assets/: {sorted(extra)}")

    passed = 0
    for rel_path, (exp_w, exp_h) in EXPECTED_SPECS.items():
        full_path = ASSETS_DIR / rel_path
        if not full_path.exists():
            errors.append(f"Missing asset: {rel_path}")
            continue

        with Image.open(full_path) as img:
            if img.mode != "RGBA":
                errors.append(f"{rel_path}: mode is {img.mode}, expected RGBA")
                continue
            if img.size != (exp_w, exp_h):
                errors.append(f"{rel_path}: size is {img.size}, expected {(exp_w, exp_h)}")
                continue

            pixels = list(img.get_flattened_data() if hasattr(img, "get_flattened_data") else img.getdata())
            bad_alpha = 0
            bad_colors: Set[Tuple[int, int, int]] = set()
            opaque_count = 0
            for r, g, b, a in pixels:
                if a not in (0, 255):
                    bad_alpha += 1
                elif a == 255:
                    opaque_count += 1
                    if (r, g, b) not in palette:
                        bad_colors.add((r, g, b))

            if opaque_count == 0:
                errors.append(f"{rel_path}: completely transparent (0 opaque pixels)")
            if bad_alpha > 0:
                errors.append(f"{rel_path}: {bad_alpha} pixel(s) have non-binary alpha (not 0 or 255)")
            if bad_colors:
                hex_list = [f"#{r:02X}{g:02X}{b:02X}" for (r, g, b) in sorted(bad_colors)[:5]]
                errors.append(f"{rel_path}: {len(bad_colors)} off-palette color(s): {hex_list}")

            # Extra check: never use pure #000000
            if (0, 0, 0) in bad_colors:
                errors.append(f"{rel_path}: contains forbidden pure black #000000")

            # Extra check for scenery_river_bg: upper sky (y<43) and outer side edges (x=0, x=179) must be transparent
            if rel_path.endswith("scenery_river_bg_180x90.png"):
                px = img.load()
                sky_leaks = sum(
                    1 for y in range(43) for x in range(180) if px[x, y][3] != 0
                )
                edge_leaks = sum(
                    1 for y in range(90) if px[0, y][3] != 0 or px[179, y][3] != 0
                )
                if sky_leaks > 0:
                    errors.append(f"{rel_path}: {sky_leaks} opaque pixels found in upper sky area (y<43)")
                if edge_leaks > 0:
                    errors.append(f"{rel_path}: {edge_leaks} opaque pixels touch outer flat side edges (x=0 or x=179)")

            if bad_alpha == 0 and not bad_colors and opaque_count > 0:
                passed += 1

    print("=" * 64)
    print(f"Codock Asset QA Verification: {passed}/{len(EXPECTED_SPECS)} PASSED, {len(errors)} ERRORS")
    print("=" * 64)
    if errors:
        for err in errors:
            print(f"  [FAIL] {err}")
        return 1
    print(f"ALL {len(EXPECTED_SPECS)} ASSETS STRICTLY COMPLIANT:")
    print("  - Exact dimensions & manifest match")
    print("  - Lossless PNG-32 RGBA")
    print("  - 100% Hard Binary Alpha (0 or 255)")
    print("  - 100% Cozy Riverbank 24 Palette (zero #000000)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
