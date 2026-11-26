# 08 — 4-Plane Reusable Translucent Depth Mist & Aerial Haze VFX

- **Milestone:** Visual Polish (Post-Phase 3B)
- **Status:** Complete (`6e34f55`)
- **Primary Files:** `src/renderer/mod.rs`, `src/renderer/scene.rs`, `scripts/art_fish_props.py`, `assets/assets_manifest.json`, `src/main.rs`

---

## 1. Overview & User Value
Replaces flat opaque mist puffs with an atmospheric, 16-bit SNES color-math inspired **4-Plane Smooth Translucent Depth Mist & Aerial Perspective Haze** system during `WeatherKind::Misty`. Gives the `180×90` riverbank diorama striking spatial depth — far mountains and valley gorges recede softly into luminous mist, mid-forest fog weaves *between* back pines and foreground trees, river-corridor mist curls *behind* the angler & boat, and delicate foreground ribbons glide *across* the water & pier — all while running on pure CPU at `< 0.1 ms/frame` and preserving 100% hard binary window alpha for Win32 click-through.

---

## 2. Functional Behavior & Rules

### Reusable 4-Tier Density-Encoded Pixel Art Assets
Instead of breaking the strict `Cozy Riverbank 24` / hard-alpha asset rules with blurry semi-transparent PNGs, mist shapes are authored as **reusable 2-frame pixel-art sprite sheets** whose 4 palette colors encode smooth atmospheric density tiers:

| Palette Color in PNG | Tier | Base Opacity | Visual Role |
|---|---:|---:|---|
| `DENIM_COZY` (`#4A6B82`) | 0 | `24%` | Soft outer atmospheric veil |
| `RIVER_SHALLOW` (`#6FA6A6`) | 1 | `44%–46%` | Translucent feathered rim |
| `WATER_FOAM` (`#DCEFED`) | 2 | `64%–68%` | Luminous mid-body cloud |
| `CREAM_PAPER` (`#F5EEDB`) | 3 | `76%–80%` | Dense misty core |

At render time, `Framebuffer::blit_mist_translucent` decodes each pixel's tier via `mist_tier_for_pixel(sc, tod)`, selects time-of-day atmospheric tint RGB (`Morning` soft teal-cream, `Day` airy aqua, `Evening` dusk lavender-blue, `Night` deep moonlit slate-teal), scales opacity by the plane's `opacity_scale` (clamped `<= 0.86`), and alpha-blends smoothly onto existing opaque diorama pixels.

### Hard Binary Window Alpha Guarantee (Zero Click-Through Regression)
- On transparent sky pixels (`dst_alpha == 0`), mist pixels are **skipped** — keeping the floating window silhouette crisp and click-through.
- **Exception (`allow_valley_fill = true` on Plane 1 only):** Inside the inner mountain gorge pocket (`density >= 0.44`, `local_y >= 34`, `local_x in 22..=156`), dense core mist bridges the valley gap with `alpha = 255` so the gorge fills naturally with deep fog without leaking outside the mountain silhouette.
- Every output pixel strictly maintains `alpha == 0` or `alpha == 255` (enforced by automated unit test!).

### 4-Plane Parallax Depth Stack (`src/renderer/scene.rs`)
1. **Aerial Perspective Haze on Layer 1 Mountains (`blit_sprite_aerial_haze`, `strength = 1.08`):** Applies a smooth vertical haze gradient (`v_grad = 0.55 + 0.45 * y_norm`) that pushes distant craggy peaks deeper into atmospheric fog.
2. **Mist Plane 1 (Far Valley & Foothill Blanket — *behind* forest & riverbank):** 4 counter-drifting `fx_mist_bank_tall` / `fx_mist_bank_low` passes (`opacity_scale` `0.68`–`0.95`, slow drift `±3px`) with `allow_valley_fill` bridging the gorge.
3. **Aerial Perspective Haze on Layer 3a Back Pines (`strength = 0.38`) + Mist Plane 2 (Mid-Forest Veil — *between* back pines and front trees/reeds):** 3 soft passes (`opacity_scale` `0.62`–`0.68`, drift `±4px`), creating unmistakable foreground-vs-midground forest depth.
4. **Mist Plane 3 (Rolling River-Corridor Fog — *behind* boat, angler, and wooden dock):** 5 wide overlapping `fx_mist_bank_low` passes hugging the reeds & upper water surface (`opacity_scale` `0.55`–`0.82`, drift `±5px`).
5. **Mist Plane 4 (Silky Foreground Water Ribbons — *in front of* boat hull & pier pilings):** 4 delicate low-opacity `fx_mist_wisp_near` / `fx_mist_bank_low` ribbons (`opacity_scale` `0.45`–`0.52`, drift `±6px`) so boat wood and night lantern glow shine smoothly right through the fog.

---

## 3. Architecture & Code Map
- `scripts/art_fish_props.py` — Procedural pixel-art generators for the 3 reusable mist sheets (`build_mist_bank_tall`, `build_mist_bank_low`, `build_mist_wisp_near`).
- `assets/assets_manifest.json` — Registers all 3 mist sheets (total project sprites: **57**).
- `src/renderer/mod.rs` — `Framebuffer::blit_sprite_aerial_haze`, `Framebuffer::blit_mist_translucent`, and `mist_tier_for_pixel`.
- `src/renderer/scene.rs` — Interleaves Aerial Haze + Mist Planes 1, 2, 3, and 4 across Layers 1, 3a, 5, and 8 when `weather == WeatherKind::Misty`.

---

## 4. UI / Visual Design & Art Assets
All 3 reusable mist assets live in `assets/vfx/` and pass strict `verify_assets.py` (100% `Cozy Riverbank 24`, 100% hard binary alpha):
- `fx_mist_bank_tall` (`assets/vfx/fx_mist_bank_tall_76x30.png` — `76×30`, 2 frames, `152×30` sheet)
- `fx_mist_bank_low` (`assets/vfx/fx_mist_bank_low_88x20.png` — `88×20`, 2 frames, `176×20` sheet)
- `fx_mist_wisp_near` (`assets/vfx/fx_mist_wisp_near_52x14.png` — `52×14`, 2 frames, `104×14` sheet)
- **Previews:** `preview/rust_peek_misty_2x.png`, `preview/rust_peek_misty_night_2x.png`.

---

## 5. Persistence & Backward Compatibility
- Purely rendering + asset upgrade; zero save-schema breaking changes. Existing `"misty"` or `"auto"` weather saves immediately display the new 4-plane mist.

---

## 6. Automated Tests & QA Verification
- `python scripts/verify_assets.py` — **57 / 57 PASSED (0 ERRORS)**.
- `test_asset_manifest_and_hard_alpha_hit_test` (`src/main.rs`) — Explicitly renders `WeatherKind::Misty` and asserts every single pixel in the `180×90` framebuffer has `alpha == 0 || alpha == 255`.
- Live release footprint verified after deployment: **3.20 MB** binary, **3.55 MB** private RAM, **14.70 MB** working set RAM.

---

## 7. Known Limitations / Future Enhancements
- Because the 3 mist sheets are fully self-contained and reusable, future **Multiple Biomes** (e.g., *Bamboo Mist Gorge*, *Moonlit Lotus Lake*) can compose the exact same `fx_mist_*` assets at custom Y-depths and opacity scales with zero new memory cost.
- Can be paired cleanly with future CPU radial lantern glow so warm lantern light illuminates nearby Plane 4 mist wisps at night.
