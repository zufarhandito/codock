# Feature 24 — Cozy Audio & Lo-Fi Studio + 1-Click Quick Productivity Popovers (`v0.2.0` Spec)

> **Status:** Complete & Visually QA'd (`53/53` tests, `0` warnings)
> **Target Release:** `v0.2.0`
> **Primary Modules:** `src/audio/music.rs` *(new)*, `src/audio/synth.rs`, `src/core/state.rs`, `src/core/i18n.rs`, `src/renderer/icons.rs`, `src/renderer/ui.rs`, `src/renderer/scene.rs`, `src/renderer/notch_ui.rs`, `src/platform/windows.rs`, `src/main.rs`

---

## 1. Overview & User Value

Codock serves two distinct daily rhythms:
1. **Work / Productivity Rhythm (used 20×/day, must be 1 click & distraction-free):** Focus Timer, Quick Tasks, Today's Agenda / Almanac Calendar, and Lo-Fi / Focus Audio.
2. **Cozy Break / Game Rhythm (used during breaks):** Archipelago World Map, Angler's Journal & Cozy Bundles, Fish Bag / Paper-Doll Wardrobe / Crafting, Shop, and Setup.

In `v0.1.0`, checking Tasks, Calendar, or Audio from Minimized mode required **2–4 clicks** and always opened the full `360×240` game dashboard, while Audio was buried inside `SETUP`. Feature 24 resolves both bottlenecks simultaneously:
- **1-Click Quick Productivity Popovers (Opsi A):** Instant, zero-distraction floating cards directly above the diorama for **Tasks**, **Agenda (+ 1-click Full Almanac)**, and **Audio/Lo-Fi Studio**, plus **0-click Windows Global Hotkeys**.
- **Pure-Rust Procedural Lo-Fi & Cozy Music Engine:** Zero audio files, zero new Cargo crates, `+0 MB` asset bloat (ZIP stays `~2.1 MB`, RAM stays `< 20 MB`, CPU `~0.3–1.2%` active / `0.00%` muted or Meeting Stealth).
- **6-Pillar Full Dashboard:** Audio graduates out of `SETUP` into its own top-level tab (`[1] Focus | [2] Audio | [3] World | [4] Bag | [5] Shop | [6] Setup`), leaving `SETUP -> GENERAL` clean and spacious.

---

## 2. Locked Design Decisions (`/grill-me`)

| # | Design Area | Locked Decision |
|---|---|---|
| **D1** | **Quick Popover Scope** | **3 Dedicated Compact Popovers:** `[✓]` -> **Quick Tasks**, `[📅]` -> **Quick Agenda Today** (with 1-click `[ALMANAC]` button to open standalone calendar window), `[♪]` -> **Cassette Audio Studio**. Each popover header includes a 1-click mini switcher `[✓] [📅] [♪]` + `[📌]` Pin + `[↗]` Full Dashboard. |
| **D2** | **Dismiss & Sticky Pin** | **Smart Auto-Close + Sticky Pin (`[📌]`):** Clicking outside (back into VS Code / Browser via `WM_ACTIVATE(WA_INACTIVE)`) or pressing `Esc` collapses the popover smoothly back to Minimized, **unless `[📌]` Pin is toggled ON** (keeps popover visible while working). |
| **D3** | **1-Click Entry Points** | **Both Peek Diorama & Bottom Taskbar Promenade:** Idle state stays 100% pure nature + hopping Si Kodock (zero UI clutter). On hover over Peek/Floating diorama OR Bottom Promenade dock, the 1-click strip `[✓ N] [📅] [♪]` appears alongside `[▶] [📌] [↗]`. |
| **D4** | **Full Dashboard Navigation** | **6-Pillar Top Nav (`360×240`):** `[1] Focus | [2] Audio | [3] World | [4] Bag | [5] Shop | [6] Setup` (Active-Expands Stardew style: `5×24px` inactive + `1×70px` active = `200px`, plenty of room before coin pill at `x=254`). Top-right speaker button remains 1-click quick mute (`M`). |
| **D5** | **Procedural Music & Mixer Pack** | **Full Studio Pack:** **4 Stations** (`Lo-Fi Beats`, `Cozy Piano` no-drum, `Biome Adaptive Radio`, `8-Bit Lullaby`) + `OFF`; **3 Independent Volumes** (`Music`, `Ambient`, `SFX`); **6 Mixer Layers** (`Rain`, `Campfire`, `Breeze`, `Vinyl`, `Brown Noise`, `Thunder`); **4 One-Click Presets** (`Rainy Lo-Fi`, `Deep Work`, `Night Camp`, `Zen Study`). |
| **D6** | **Global Hotkeys (0-Click)** | **Included, Default ON (toggleable in `Setup -> General`):** `Alt+Shift+T` (Quick Tasks), `Alt+Shift+C` (Quick Agenda), `Alt+Shift+L` (Audio / Lo-Fi Deck), `Alt+Shift+F` (Play/Pause Focus). Registered safely via Win32 `RegisterHotKey` with graceful failure if another app already claims a combo. |
| **D7** | **Living Cozy Integration** | **Both Default ON (toggleable in `Setup -> General`):** (1) **Pomodoro Auto-Mood Shift** (warmer/calmer low-pass & minimal phrasing during Focus; lighter/brighter tone during Break; instant `0.35s` fade to `0.00%` CPU on Meeting Stealth); (2) **Diorama Music Reactivity** (wooden mini-radio on dock + floating pixel notes + Si Kodock softly bobbing to active BPM). |

---

## 3. Pure-Rust Procedural Music & Soundscape Engine

### 3.1 Architecture (`src/audio/music.rs` + `src/audio/synth.rs`)
- **Zero external audio crates, zero MP3/OGG assets, zero heap allocations inside `render_i16`.**
- Runs inside the existing `codock-audio` background thread (`44.1 kHz` stereo, 3 × 2048-frame WinMM ring buffers = `24 KB`).
- **Resource Budget:**
  - Additional RAM: **`< 100 KB`** (6 polyphonic voice structs + 3 drum synths + generative sequencer + stereo feedback delay buffer `2 × 4096 f32 = 32 KB`).
  - CPU Active: **`~0.3% – 1.2%`** (strict 6-voice cap, no oversampling, lazy-skip when `station == Off` or a mixer layer is disabled).
  - CPU Muted / Meeting Stealth: **`0.00%`** (`WaveOutStream` released, thread blocks on `rx.recv()`).

### 3.2 The 4 Procedural Music Stations (`MusicStation` enum)
| Station | Tempo | Musical Palette & DSP Synthesis |
|---|---|---|
| **`LoFi` (`Lo-Fi Beats`)** | `72 BPM` | 2-operator FM Rhodes electric piano (`maj7` / `min9` / `add9` generative jazz chord progressions shifting every 4 bars), slow `0.35 Hz` tape wow/flutter drift, warm sine sub-bass, lazy swung boom-bap drums (pitch-swept sine kick, filtered noise+tri rim/snare, swung closed hat), cassette `2.6 kHz` low-pass + `tanh` warmth. |
| **`Piano` (`Cozy Piano`)** | `62 BPM` | **Zero drums** for deep reading/coding. Soft felt-piano timbre (warm fundamental + mellow 2nd/3rd harmonics with gentle attack & long decay) + airy sustained pad + gentle pentatonic/lydian top notes. |
| **`Biome` (`Biome Radio`)** | `66–74 BPM` | **Adapts automatically to active Biome:**<br>- *Cozy Riverbank:* Warm Rhodes Chill (`70 BPM`)<br>- *Bamboo Mist Gorge:* Pentatonic plucked Koto / Guzheng + breathy bamboo flute notes (`64 BPM`)<br>- *Coral Cove:* Sunny Kalimba / tropical acoustic pluck bounce (`74 BPM`)<br>- *Maple Vale:* Autumn felt acoustic / cozy music-box twilight chords (`66 BPM`) |
| **`EightBit` (`8-Bit Lullaby`)** | `76 BPM` | Soft low-passed NES/GameBoy triangle bass + gentle 25% pulse-wave lullaby arpeggios + tiny soft noise brush — explicitly filtered below `2.2 kHz` so it sounds warm and sleep-friendly, never harsh. |
| **`Off` (`Ambience Only`)** | `0` | Music synth skipped (`0%` music CPU); only nature ambience, mixer layers, and SFX play. |

### 3.3 Expanded 6-Layer Soundscape Mixer
1. **Rain** *(existing)* — soft lo-fi rain hiss + surface droplets
2. **Campfire** *(existing)* — warm hearth rumble + organic wood crackle pops
3. **Breeze** *(existing)* — undulating filtered forest wind
4. **Vinyl Crackle** *(new)* — gentle low-passed pink tape hiss + sparse Poisson-process dust pops
5. **Brown Noise** *(new)* — leaky-integrated white noise (`1/f²` deep rumble, high-passed gently at `40 Hz` + low-passed at `480 Hz` for smooth deep-work/ADHD focus masking, `< 0.1%` CPU)
6. **Distant Thunder** *(new)* — rare, soft, rolling low-frequency thunder swells (`55–140 Hz`) every 12–28s; pairs naturally with Rain

### 3.4 4 One-Click Mood Presets (`AudioPreset`)
- **`RAINY LOFI`**: `LoFi` (`Music 80%`, `Ambient 60%`) + `Rain` + `Vinyl`
- **`DEEP WORK`**: `Piano` (`Music 60%`, `Ambient 60%`) + `Brown Noise`
- **`NIGHT CAMP`**: `Off` (`Ambient 80%`) + `Campfire` + `Breeze`
- **`ZEN STUDY`**: `Biome` (`Music 65%`, `Ambient 55%`) + `Breeze`

### 3.5 Pomodoro Auto-Mood Shift
When `pomodoro_auto_mood == true`:
- **Focus running:** Cassette LP cutoff gently warms (`~2.2 kHz`), drum/melody density slightly sparser for zero distraction.
- **Break active:** Cutoff opens slightly (`~3.4 kHz`), melody phrasing slightly livelier and warmer.
- **Meeting Stealth:** Master smooth `0.35s` fade-out to `0.00%` CPU across Music + Ambient + SFX.

---

## 4. UI / UX Architecture & Exact Geometry

### 4.1 1-Click Quick-Launch Bar (Minimized Peek & Bottom Promenade)
- **Idle State:** Unchanged (100% pure diorama / lush Bottom Promenade with hopping Si Kodock).
- **Hover State (`180×90` / `180×135` Diorama):**
  - **Top-Left Quick Productivity Cluster (`14×14` crisp icon buttons):**
    - `[✓]` (`x=4, y=4`): Open **Quick Tasks Popover** (+ tiny amber badge dot/digit if open tasks > 0)
    - `[📅]` (`x=20, y=4`): Open **Quick Agenda Popover** (+ warm dot if a meeting starts within 15 min)
    - `[♪]` (`x=36, y=4`): Open **Quick Audio / Lo-Fi Popover** (filled `AMBER_GOLD` when Music playing, `SAGE_LEAF` when Ambience playing, `PARCHMENT_MID` when muted; right-click quick-mutes!)
  - **Top-Right Core Controls (compact):** Timer (`25:00`) + `[📌]` Pin/Auto-Hide + `[▶]` Play/Pause + `[↗]` Expand Full Dashboard.
  - **Bottom Promenade Hover:** Hovering the dock area smoothly reveals the diorama with the exact same 1-click buttons ready immediately (1 hover + 1 click -> Tasks / Agenda / Lo-Fi!).

### 4.2 Compact Quick-Popovers (`UiMode::QuickPopover(QuickPopoverKind)`)
- **Zero-Jump Window Geometry:**
  - Logical framebuffer: **`260 × 238`** (or `260 × 283` when Biome 4 Maple Vale tall `180×135` is active).
  - Top region **`260 × 144`** (`x=0..260, y=0..144`): Crisp 9-slice wooden popover card with **strict hard binary alpha (`255`)**.
  - Bottom-right region (`x=80..260, y=148..238`): Live diorama anchored directly underneath in its exact original screen position (surrounding `x=0..80, y=144..238` is `alpha=0` click-through!).
- **Unified Popover Header (`y=6..21`, `x=8..252`):**
  - Left 1-click switcher pills: `[✓]` | `[📅]` | `[♪]` (active pill expanded with short label: `TASKS`, `AGENDA`, `AUDIO`).
  - Right controls: `[📌]` Sticky Pin (glows `SAGE_LEAF` when pinned so clicking VS Code won't close it), `[↗]` Open Full Dashboard, `[×]` Close to Diorama (`Esc`).
- **Popover Bodies (`x=8..252, y=26..138`):**
  - **Quick Tasks (`QuickPopoverKind::Tasks`):** Source toggle (`Local` / `Google`), quick add input box + `[+]` button, scrollable 4-row task checklist (1 click to complete & earn +10C), mouse wheel scroll.
  - **Quick Agenda (`QuickPopoverKind::Agenda`):** Today's date header + `[+ NEW]` + **`[ALMANAC]`** 1-click button (opens full standalone Angler's Almanac window), next upcoming meeting highlight card with 1-click `[MEET]` & `[FOCUS]`, scrollable today's event list.
  - **Quick Audio (`QuickPopoverKind::Audio`):** Compact Retro Wooden Cassette Window (spinning reels + active station + BPM + 5-bar EQ) + Master `[ON/OFF]`, 5 Station pills (`LOFI | PIANO | BIOME | 8BIT | OFF`), 3 compact volume steppers (`MUS`, `AMB`, `SFX`), 6 Mixer icon toggles (`RAIN`, `FIRE`, `WIND`, `VINYL`, `BROWN`, `THNDR`), and 4 one-click Preset pills!

### 4.3 Full Dashboard (`[↗]` Expanded `360×240`) — 6-Pillar Top Nav
- **Top Bar (`y=7..22`):**
  - `[1]` **FOCUS** (Tasks | Agenda | Stats)
  - `[2]` **AUDIO** (Full spacious `340×99` Cassette Deck + 6-Layer Soundscape Mixer + 4 Presets)
  - `[3]` **WORLD** (Map | Journal | Bundles | Fishpedia)
  - `[4]` **BAG** (Fish | Mats | Style | Craft)
  - `[5]` **SHOP** (Store | Boutique | Orders)
  - `[6]` **SETUP** (General | Account | `v0.2.0 [UPD]`)
- **`SETUP -> GENERAL` (Decluttered 2-Column Layout):**
  - Left (`DISPLAY & WINDOW`): Scale (`1x/2x/3x`), Time, Weather, Always On Top, Notch/Dock.
  - Right (`PREFERENCES & HOTKEYS`): Language (`EN/ID`), Global Hotkeys (`ON/OFF` with `Alt+Shift+T/C/L/F` legend), Pomodoro Auto-Mood (`ON/OFF`), Diorama Music Notes (`ON/OFF`).

### 4.4 Diorama Music Reactivity
- When `sound_enabled && music_station != Off && !meeting_stealth_active && diorama_music_notes`:
  - A compact handcrafted pixel **Wooden Mini-Radio** sits neatly on the dock with a glowing amber tuning LED.
  - Gentle pixel music notes (`♪`) drift upward above the radio every ~1.2s (strict `Cozy Riverbank 24`, hard binary alpha `255`).
  - **Si Kodock** adds a gentle `1px` rhythmic bob synchronized to the active station's BPM (`62–76 BPM`) while idling!

---

## 5. Persistence & Backward Compatibility

All new fields in `SettingsData` (`src/core/state.rs`) MUST carry `#[serde(default = "...")]` so existing `v0.1.0` `save_data.json` files load seamlessly without reset:
- `music_station: MusicStation` (`default = MusicStation::Off` on upgraded saves so audio doesn't unexpectedly change, or `MusicStation::LoFi` ready on click — **Decision:** default `MusicStation::LoFi` while `sound_enabled` remains `false` by default, so turning Audio ON immediately plays cozy Lo-Fi + Ambience, while muted users stay 100% silent!)
- `music_volume: f32` (`default = 0.70`)
- `mixer_vinyl: bool` (`default = false`)
- `mixer_brown_noise: bool` (`default = false`)
- `mixer_thunder: bool` (`default = false`)
- `pomodoro_auto_mood: bool` (`default = true`)
- `diorama_music_notes: bool` (`default = true`)
- `global_hotkeys_enabled: bool` (`default = true`)

---

## 6. Windows Global Hotkeys (`src/platform/windows.rs`)

Registered via `RegisterHotKey` on the main Win32 HWND when `global_hotkeys_enabled == true`, unregistered cleanly on toggle OFF and on `WM_DESTROY`:
- `HOTKEY_TASKS (1)` -> `MOD_ALT | MOD_SHIFT | MOD_NOREPEAT` + `'T'` -> Toggle `QuickPopover(Tasks)` & bring foreground
- `HOTKEY_AGENDA (2)` -> `MOD_ALT | MOD_SHIFT | MOD_NOREPEAT` + `'C'` -> Toggle `QuickPopover(Agenda)` & bring foreground
- `HOTKEY_AUDIO (3)` -> `MOD_ALT | MOD_SHIFT | MOD_NOREPEAT` + `'L'` -> Toggle `QuickPopover(Audio)` & bring foreground
- `HOTKEY_FOCUS (4)` -> `MOD_ALT | MOD_SHIFT | MOD_NOREPEAT` + `'F'` -> Toggle Focus Play/Pause (with non-intrusive toast / chime)

---

## 7. Automated Tests & Visual QA Plan

1. **Unit Tests (added to `src/main.rs`):**
   - `test_feature24_procedural_music_stations_mixer_presets_and_stealth_zero`: verifies all 4 stations (`LoFi`, `Piano`, `Biome`, `EightBit`) + `Off` generate non-silent bounded stereo PCM (`[-1.0, 1.0]`, no NaN/Inf), all 6 mixer layers (`Rain`, `Campfire`, `Breeze`, `Vinyl`, `Brown`, `Thunder`) contribute cleanly, all 4 mood presets apply expected settings, Pomodoro Auto-Mood modulates cutoff, and Mute/Meeting Stealth fades cleanly to `is_effectively_silent()`.
   - `test_feature24_quick_popovers_pin_autoclose_six_pillars_and_hard_alpha`: verifies `UiMode::QuickPopover` transitions (`Tasks`, `Agenda`, `Audio`), auto-close on focus loss when unpinned vs stays open when pinned, 6-pillar navigation (`1..6` shortcuts), backward-compatible `v0.1.0` `SaveData` JSON migration, and strict hard binary alpha (`0` or `255`) across all 3 popovers + `AUDIO` tab + Peek quick-bar!
2. **Preview Dumps (`--dump-preview`):**
   - `preview/rust_peek_quickbar_2x.png`
   - `preview/rust_popover_tasks_2x.png`
   - `preview/rust_popover_agenda_2x.png`
   - `preview/rust_popover_audio_2x.png`
   - `preview/rust_tab_audio_2x.png`
   - `preview/rust_tab_setup_general_2x.png` (updated decluttered General tab)
