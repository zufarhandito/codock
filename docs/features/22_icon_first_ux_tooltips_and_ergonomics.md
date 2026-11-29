# Feature 22 — Icon-First UI Overhaul, Expanded Hover Tooltips & Desktop Ergonomics

> **Status:** Complete & Visually QA'd  
> **Primary Modules:** `src/renderer/icons.rs`, `src/renderer/ui.rs`, `src/platform/windows.rs`, `src/core/state.rs`, `src/core/i18n.rs`, `src/renderer/account_ui.rs`

---

## 1. Overview & User Value

Feature 22 transforms Codock's `360×240` Expanded Dashboard from text-heavy button rows into a cohesive, **Stardew-inspired icon-first pixel-art interface** backed by native desktop ergonomics:

- **33 Handcrafted Pure-Rust Mini Pixel Icons (`src/renderer/icons.rs`):** Strictly `Cozy Riverbank 24`, zero `#000000`, hard binary alpha `255`, zero heap allocations.
- **Stardew-Style Active-Expands Top Nav:** Inactive top tabs render as crisp `28×15` icon buttons with unobstructed corner notification dots (fixing dot-on-letter overlap!), while the active tab expands to `74×15` with both Icon + Label.
- **Unified Expanded Mode Hover Highlights, `IDC_HAND` Cursor & 150ms Tooltips:** Every icon-only button across the dashboard shows a warm `HONEY_GLOW` hover border, native hand cursor, and a crisp localized pixel tooltip after 150ms.
- **Dashboard Mouse Wheel & Keyboard Shortcuts:** Smooth mouse wheel scrolling across all lists/grids (`TASKS`, `AGENDA`, `STATS` weeks, `FISHPEDIA`, `BAG`, `STYLE/WARDROBE`, `CRAFT`, `OUTFIT`) plus lightweight keyboard shortcuts (`1–5`, `Space`, `M`, `Esc`).
- **Clear Visual Hierarchy & Contextual Shortcuts:** Clickable buttons feature crisp `INK_PLUM` borders + 1px top highlight bevels; non-clickable status readouts use flat recessed `CEDAR_BASE` pills; `BAG -> FISH` offers a 1-click `[🎁 BND]` jump straight to the fish's Bundle slot; Companion Card Weather pill & Gear stats are directly clickable.

---

## 2. Key UI Upgrades by Tab

- **Top Nav:** 5 Active-Expands pillar tabs (`28px` inactive icon / `74px` active icon+label) + compact recessed Coin pill + Audio & Minimize buttons with top highlight bevels.
- **`FOCUS`:** Compact `25/5 | 50/10 | ⏱ SW`, icon-only `[▶/⏸]` & `[↺]`, recessed `Sess: N | Xm Focus` status pill, icon sub-tabs (`TASKS | AGENDA | STATS`), icon-only Agenda `[+]`, `[🎥]` Meet, and `[▶]` Focus buttons (+44px wider event titles!).
- **`WORLD`:** Icon + Label sub-tabs (`📍 SPOTS | 📖 JOURNAL | 🎁 BUNDLES | 🐟 FISHPEDIA`), recessed context pill, envelope icons on `[NOTES]`/`[READ NOTE]`, and gift icon on `[DONATE]`.
- **`BAG`:** Renamed EN sub-tab `GEAR` → `STYLE` (eliminating duplicate `GEAR` label); **`BAG -> STYLE` Wardrobe** collapses 2 rows of 10 text buttons into **1 clean row of 10 live `22×18` garment/gear/shop pixel-icon buttons** + active category breadcrumb + icon `[🧍 POSE]` & `[🎲 RND]`; **`BAG -> FISH`** upgrades `[LOCK]` to a padlock icon button and adds a 1-click `[🎁 BND]` jump shortcut when a fish is wanted by an unlocked Bundle.
- **`SHOP -> STORE`:** Coin icon on bait `[BUY]`, icon-only `[✓]`/`[🪝]` bait equip toggle, and `14×14` pixel Rod / Boat / Basket icons inside the 3 right-hand upgrade cards.
- **`SETUP -> GENERAL` & `ACCOUNT`:** Sun/Sunset/Moon/Clock & Weather icons on `Time`/`Weather`, icon-only `[🌧️]` `[🔥]` `[🍃]` Soundscape Mixer toggles, golden Bell icon on `[TEST CHIME]`, and readable `ONLN`/`OFFLN` mock network toggle.

---

## 3. Automated Tests & Visual QA

- **50/50 Unit Tests Passing, 0 Compiler Warnings** (`cargo test` & `cargo build --release`):
  - New test #50: `test_feature22_icon_first_hover_tooltip_wheel_shortcuts_and_bundle_jump` (verifies `OpenBundleForFish`, dashboard `WM_MOUSEWHEEL` scrolling, `1–5`/`Space`/`M`/`Esc` layered shortcuts, and strict binary alpha `0`/`255` on Expanded hover tooltips).
- **New Preview Capture:** `preview/rust_expanded_tooltip_2x.png` + all refreshed `preview/rust_tab_*.png` screenshots visually inspected pixel-by-pixel.
