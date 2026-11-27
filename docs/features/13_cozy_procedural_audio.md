# Feature 13 — Pure-Rust Procedural Cozy Audio Engine

## 1. Overview & User Value
Codock now includes a **100% original, pure-Rust procedural DSP cozy soundscape & SFX engine** with **zero third-party sound files** and **zero extra Cargo crates**.
- **Adaptive Focus Ambience:** Plays continuously across **Notch**, **Peek**, and **Expanded** modes whenever `Audio = ON`, smoothly crossfading between each biome's natural soundscape (*Cozy Riverbank*, *Bamboo Mist Gorge*, *Coral Cove*), active weather (`Sunny`, `Breezy`, `CozyRain`, `Misty`), and Day/Night fauna (daytime songbirds vs. nighttime crickets).
- **Zero-Stress Control:** 1-click Mute/Unmute directly on the **Peek Toolbar** (pixel-art speaker icon + 150ms localized tooltip), in **LOG Settings** (`Audio: ON/OFF/STEALTH` + `AMB:%` + `SFX:%`), and in the **System Tray** menu (`Cozy Audio`).
- **Meeting Stealth Auto-Mute & 0% Idle CPU:** Automatically fades out smoothly and closes the Win32 `waveOut` device (parking the audio thread at **0.00% CPU**) whenever `Audio = OFF` or **Meeting Stealth** is active.

---

## 2. Functional Behavior & Rules

### Adaptive Per-Biome & Weather Soundscapes (`src/audio/synth.rs`)
- **Cozy Riverbank (`CozyRiverbank`):** Warm low-passed Paul Kellet pink-noise river stream with gentle LFO current swell, stereo water droplets, daytime melodic songbird chirps (`Morning`/`Day`), and nighttime rhythmic crickets (`Evening`/`Night`).
- **Bamboo Mist Gorge (`BambooMistGorge`):** Silky cliff waterfall broadband wash, stereo bamboo-grove wind rustle, and meditative hollow *shishi-odoshi* bamboo knocks.
- **Coral Cove (`CoralCove`):** Slow stereo ocean swell waves, airy surf foam crests, and subtle underwater reef bubble clusters.
- **Weather Layering:**
  - `CozyRain`: Band-shaped lo-fi rainfall wash + randomized surface raindrop patters.
  - `Breezy`: Stereo bandpass wind-rustle modulation.
  - `Misty`: Subtle high-frequency hush dampening for tranquil depth.
- **River Frenzy:** Subtle harmonic sparkle boost during active `River Frenzy`.

### Polyphonic Cozy SFX (`SfxEvent`, 24-Voice Pool)
- `Cast`: Soft upward-chirping bobber *plop!* on manual or auto cast.
- `Bite`: Gentle wooden float *tug/nudge* cue on fish bite (`Reeling` phase).
- `Catch { stars, is_rare }`: Warm pentatonic kalimba arpeggio (1★–3★ chord richness + high shimmer on Rare/Mythic/3★ catches).
- `FrogRibbit`: Cute dual-croak formant chirp when clicking **Si Kodock** (diorama or Bottom Taskbar Promenade).
- `FocusComplete` / `BreakComplete`: Gentle major-9th wind-chime completion chord / warm return bell.
- `FrenzyStart`: Sparkling ascending water chime.
- `SailWhoosh`: Soft oceanic breeze whoosh when sailing between biomes.
- `CoinClink`: Crisp double-clink when selling fish, buying gear, claiming Daily Orders, crafting items, or adjusting `SFX:%` preview.

### Controls & Volume Steps
- **Toggle Audio (`ToggleSound`):** Available on Peek Toolbar (`ui_icons` frame `11` ON / `12` OFF), `LOG` Settings (`Audio: ON/OFF/STEALTH`), and System Tray (`IDM_TOGGLE_AUDIO`).
- **Independent Volume Cycles (`LOG` Settings):**
  - `AMB:%`: cycles `0% → 25% → 50% → 65% → 85% → 100%` (default `65%`).
  - `SFX:%`: cycles `0% → 25% → 50% → 75% → 100%` (default `75%`, plays a soft `CoinClink` test chime).
- **Limiter & Fade:** 44.1 kHz 16-bit stereo PCM with DC-blocking HPF, click-free ~0.35s exponential gain smoothing, and soft `tanh` limiter (zero hard clipping).

---

## 3. Architecture & Code Map
- `src/audio/synth.rs` — Pure-Rust DSP engine (`CozySynth`, `AudioSnapshot`, `SfxEvent`, `FastRng`, Paul Kellet `PinkNoise`, `OnePoleLP`/`OnePoleHP`, `BiquadBP`, 24-voice polyphonic pool with ambient-first voice stealing, `render_i16`, `is_effectively_silent`).
- `src/audio/mod.rs` — Zero-dependency Windows `winmm.dll` streamer (`AudioHandle`, `WaveOutStream`, triple-buffered `2048`-frame ring, automatic device close & blocking channel wait at 0% CPU when muted/stealth, clean `Drop` shutdown).
- `src/core/state.rs` — `SettingsData` (`sound_enabled: true` default for new saves, `ambient_volume: 65`, `sfx_volume: 75`), `pending_sfx`, `toggle_sound()`, `cycle_ambient_volume()`, `cycle_sfx_volume()`, `push_sfx()`, `take_pending_sfx()`, `audio_snapshot()`, plus SFX hooks across fishing, Pomodoro, crafting, frog clicks, and biome sailing.
- `src/platform/windows.rs` — Spawns `AudioHandle` in `run_windows_app`, syncs `AudioSnapshot` & drains `pending_sfx` via `AppRuntime::sync_audio()` in `WM_TIMER`, `handle_click`, and `WM_COMMAND`, and handles `IDM_TOGGLE_AUDIO`.
- `src/platform/tray.rs` — Adds checked `Cozy Audio` (`IDM_TOGGLE_AUDIO = 2010`) menu item.
- `src/renderer/scene.rs` — Adds 4th Peek Toolbar button (`14×14` pixel speaker icon + 150ms localized tooltip) and shifts clock right-edge cleanly.
- `src/renderer/ui.rs` — Adds `UiAction::{ToggleSound, CycleAmbientVolume, CycleSfxVolume}`, compact `Top`+`Notch` row, `Audio: [ON/OFF/STEALTH]`, and `[AMB:xx%]` `[SFX:xx%]` controls in `LOG` Settings.
- `src/core/i18n.rs` — Bilingual EN/ID strings (`tray_audio`, `tip_audio_mute`, `tip_audio_unmute`).

---

## 4. UI / Visual Design & Art Assets
- `scripts/art_fish_props.py` (`make_ui_icons`): Added frame `11` (Speaker ON with crisp sound waves) and frame `12` (Speaker OFF with coral-red mute `x`) in strict `Cozy Riverbank 24` palette.
- `assets/ui/ui_icons_12x12.png`: Expanded to `156×12` (`13` frames), updated in `assets/assets_manifest.json` and `scripts/verify_assets.py` (`122/122 PASSED, 0 ERRORS`).
- Previews: `preview/rust_peek_2x.png` (4-button Peek Toolbar) and `preview/rust_tab_log_2x.png` (upgraded `LOG` Settings panel).

---

## 5. Persistence & Backward Compatibility
- Added `ambient_volume: u8` (`#[serde(default = "default_ambient_volume")]` = `65`) and `sfx_volume: u8` (`#[serde(default = "default_sfx_volume")]` = `75`) to `SettingsData` in `src/core/state.rs`.
- Existing v1/v2 `save.json` files without those keys deserialize seamlessly with `65`/`75` defaults and preserve the user's saved `sound_enabled` flag; fresh saves default to `sound_enabled: true`.

---

## 6. Automated Tests & QA Verification
- `test_procedural_audio_engine_biomes_sfx_and_stealth_mute` (`src/main.rs`): Verifies non-silent, non-clipping stereo PCM across all 3 biomes + `CozyRain` + `Night`, verifies audible transients for all 9 `SfxEvent` variants, and confirms smooth fade to `is_effectively_silent() == true` on Meeting Stealth and manual mute.
- `test_audio_settings_backward_compat_ui_and_triggers` (`src/main.rs`): Verifies legacy `SettingsData` deserialization, state toggles/volume cycles/SFX queues, Peek Toolbar & LOG Settings hit rects, and strict binary window alpha (`0`/`255`).
- Verified `python scripts/verify_assets.py` (`122/122 PASSED, 0 ERRORS`), `cargo test` (`35/35 passed, 0 warnings`), and `cargo build --release` (zero extra crates, `~3.3 MB` release binary).

---

## 7. Known Limitations / Future Enhancements
- Currently uses Windows native `winmm.dll` (`waveOut*`); non-Windows targets gracefully run as a silent no-op worker stub.
- Future optional polish: custom Lo-Fi pentatonic ambient melody toggle (optional off-by-default cozy kalimba chords).
