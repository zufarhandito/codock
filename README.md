# Codock

**Codock** is an ultra-lightweight, 16-bit cozy pixel-art desktop taskbar idle fishing & productivity companion for Windows — built in pure Rust (`~3.3 MB` exe, `< 20 MB` RAM, zero Electron/WebView).

## Features
- **Magnetic Multi-Edge Smart Notch:** Dock Codock to the Top, Bottom (full-taskbar transparent promenade with autonomous hopping **Si Kodock**), Left, or Right edge of any monitor, or float it freely with pixel-accurate click-through.
- **Zero-Stress Focus Companion:** Pomodoro (`25/5`), Deep Work (`50/10`), Stopwatch, Focus Streaks & 12-week history, optional Google Calendar / Tasks / Drive Cloud Save, standalone **Angler's Almanac**, and **Meeting Stealth** auto-pause & auto-mute.
- **4 Handcrafted Biomes & Guided Story:** Progress through **Cozy Riverbank**, **Bamboo Mist Gorge**, **Coral Cove**, and **Maple Vale** via **The Old Angler's Journal** (4 chapters, 5 bilingual EN/ID Grandpa Letters, 4 manual-donation Cozy Bundles, 36 species with Fishpedia Habitat Clues, and 0% Pay-to-Win).
- **Modular Paper-Doll Wardrobe & Procedural Audio:** Mix-and-match stat-free outfits & dock decor, plus a pure-Rust procedural cozy soundscape engine (biome ambience + Rain / Campfire / Wind mixer).
- **One-Click Auto-Updates:** Automatically checks GitHub Releases, shows a cozy update prompt with real-time progress bar & SHA-256 verification, and restarts cleanly while keeping `%APPDATA%\codock\codock\save_data.json` untouched.

## Download & Run (Windows x64)
1. Download `Codock-vX.Y.Z-windows-x64.zip` from [GitHub Releases](https://github.com/zufarhandito/codock/releases/latest).
2. Extract the folder anywhere and double-click **`codock.exe`**.

## Useful CLI Flags
- `--fast-demo` — Accelerated timers, bites, weather, and wildlife for quick previews.
- `--unlock-all` — Temporarily unlocks all 4 biomes in memory for demos/QA.
- `--mock-google` — Offline deterministic mock Google Calendar/Tasks/Drive backend.
- `--mock-update` — Simulates an available update + download progress + restart flow offline.
