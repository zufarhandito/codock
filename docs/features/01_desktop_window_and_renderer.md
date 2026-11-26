# 01 — Desktop Window, CPU Renderer & Art Pipeline

- **Milestone:** Build 1 (MVP)
- **Status:** Complete (`c85dbce`, continuously extended through `6e34f55`)
- **Primary Files:** `src/platform/windows.rs`, `src/platform/tray.rs`, `src/renderer/mod.rs`, `src/renderer/palette.rs`, `src/renderer/font.rs`, `src/renderer/scene.rs`, `src/storage/mod.rs`, `src/core/i18n.rs`, `src/assets/*`

---

## 1. Overview & User Value
Provides an ultra-lightweight (`~3.5 MB` Private RAM / `~14.7 MB` Working Set, `3.20 MB` release exe), GPU-free, WebView-free 16-bit pixel-art desktop companion anchored seamlessly above the Windows taskbar. Empty sky pixels pass mouse clicks straight through to underlying work apps (VS Code, browsers, etc.).

## 2. Functional Behavior & Rules
- **Two Viewport Modes:**
  - **Peek Mode:** `180×90` logical px (default `2x` = `360×180` screen px). Shows only the organic floating riverbank diorama + bottom focus progress bar + minimal top-right Peek controls (clock, pause/resume, expand).
  - **Expanded Mode:** `360×240` logical px (`2x` = `720×480` screen px). Wooden 9-slice dashboard on top (`360×150`) + Companion Status Card bottom-left (`180×90`) + live animated diorama bottom-right (`180×90`).
- **Integer Scaling:** `1x`, `2x`, `3x` nearest-neighbor scaling (persisted in `SettingsData.scale`).
- **Always-on-Top & Taskbar Anchoring:** Snaps cleanly to the desktop work area (`SPI_GETWORKAREA`), supports dragging horizontally/freely and toggling Always-on-Top (`SettingsData.always_on_top`).
- **System Tray (`src/platform/tray.rs`):** Always-accessible tray menu to Show/Hide, toggle Peek/Expand, open Angler's Almanac, or Quit cleanly (saving state before exit).
- **4-Period Day/Night Cycle:** Automatic local-clock mapping (`Morning`, `Day`, `Evening`, `Night`) or manual override (`SettingsData.time_mode`: `auto`, `morning`, `day`, `evening`, `night`). Uses exact palette-LUT tinting (`apply_time_tint`), plus time-specific celestials (sunrise, clouds, sunset, crescent moon + twinkling stars, fireflies, glowing dock lantern).
- **Bilingual Localization (`src/core/i18n.rs`):** Auto-detects Windows OS locale (`Locale::En` vs `Locale::Id`) for all UI strings, fish names, gear names, and message bottle quotes.
- **Atomic Persistence (`src/storage/mod.rs`):** Writes `save.json` via temporary file + atomic rename (`write_save_atomic`) to prevent corruption on crash/power loss.

## 3. Architecture & Rendering Pipeline
1. Logical `Framebuffer` (`Vec<u8>` RGBA8) rendered in pure Rust CPU code at `180×90` or `360×240`.
2. Custom crisp 5×7 bitmap pixel font (`src/renderer/font.rs`) with clipped and outlined drawing helpers.
3. `Framebuffer::scale_to_bgra_premul` performs fast nearest-neighbor integer scaling with row-copy `copy_within`.
4. `DibSurface` (`CreateDIBSection` top-down 32-bit DIB) updates the layered Win32 window via `UpdateLayeredWindow` (`ULW_ALPHA`).
5. **Hard Binary Window Alpha (`0` or `255`):** `Framebuffer::hit_test_scaled` and Win32 `WM_NCHITTEST` enforce pixel-accurate click-through on alpha `0` pixels.

## 4. Art Pipeline & Strict QA
- **Master Palette:** `assets/palette/cozy_riverbank_24.hex` (exact 24 cozy colors; zero `#000000`, 1px `#241F2B` Ink Plum outlines).
- **Manifest:** `assets/assets_manifest.json` registers all **57 sprites** loaded by `AssetBank::load_from_root`.
- **Automated Generator & Validator:** `scripts/generate_assets.py` + `scripts/verify_assets.py` verify exact pixel dimensions, manifest sync, PNG-32 RGBA format, hard binary alpha (`0`/`255`), and 100% palette compliance.
- **Headless Preview Dumper:** `codock.exe --dump-preview` renders 2x PNG snapshots (`preview/rust_*.png`) for visual regression QA.

## 5. Automated Tests
- `test_json_save_load_roundtrip`
- `test_asset_manifest_and_hard_alpha_hit_test`
