# Feature 28 — Official Codock Website (`web/`, Astro 5 + Expanded 1:1 Scale Maple Vale Hero)

> **Milestone:** Web Presence (`distnc.my.id`)  
> **Status:** Complete (Astro 5 Static SSG + Cloudflare Pages Ready, 0 MB RAM on VPS)

---

## 1. Overview & Aesthetic Philosophy
Codock's official website lives in [`web/`](../../web) as an ultra-lightweight **Astro 5** static site deployed to **Cloudflare Pages** (`https://distnc.my.id`) with **0 MB RAM / 0% CPU impact** on the Jakarta VPS.

- **Organic Living Pixel-Art World (Zero Boxy SaaS Cards):** Strictly uses `Cozy Riverbank 24` hues (`#F5EEDB`, `#241F2B`, `#8F603E`, `#487649`, `#F4CE72`) and authentic **16-bit stepped-pixel bevel buttons** matching `src/renderer/ui.rs`.
- **Full-Screen 6-Layer Expanded 1:1 Codock-Scale Maple Vale Hero (`440×220` -> `100vh`):**
  - Generated via [`scripts/art_web_maple_expanded.py`](../../scripts/art_web_maple_expanded.py) — expands Biome 4 (`180×135`) naturally to widescreen `440×220` at exact 1:1 chibi sprite scale with detailed half-timber cottages, Bell Tower, Bezier-branched feathery maple trees, stone arch bridge, cedar pier anchored to a mossy granite mini-island, and grounded stone perch for Si Kodock.
  - All **6 panoramic PNG layers (`40.0 KB`) + 10 real multi-frame Codock sprite sheets (`5.4 KB`) total only `45.4 KB`**!
  - Rendered on a crisp `image-rendering: pixelated` 60 FPS `<canvas>` with integer-snapped mouse parallax, 2 seamless drifting mist layers, real-time shimmering mirror-lake water reflections, Bayer-dithered Day/Evening/Night skies, live animated wildlife (deer, fox, duck, Si Kodock), 2 bobbing boats + fishing rods & ripples, pier coffee-break angler, crackling campfire + sparks, chimney smoke, flickering lantern halos, falling maple leaves, and twinkling night stars/moon/fireflies.
  - Auto-pauses via `IntersectionObserver` & `document.hidden` when scrolled past or tabbed away, and respects `prefers-reduced-motion`.
- **Bilingual (`ID` / `EN`) & Mood Switcher (`Day` / `Evening` / `Night`):** Persisted in `localStorage` across all pages (`/`, `/changelog`, `/guide`).
- **Live Jakarta Server Status:** Fetches real-time `online_sessions` and `active_rooms` from `https://codock.distnc.my.id/health` (enabled via `Access-Control-Allow-Origin: *` in `server/src/main.rs`).

---

## 2. File Map
- `scripts/art_web_maple_expanded.py` — Generates the 6 `440×220` Maple Vale panoramic pixel-art depth layers + `2x` QA preview.
- `web/public/images/maple_expanded/` — 6 depth layers + 10 real multi-frame Codock sprite sheets (`45.4 KB` total).
- `web/src/data/site.ts` — Single source of truth for version, GitHub Releases link, server health URL, support links (Trakteer/Saweria/Ko-fi), 5 biomes, and changelog entries.
- `web/src/styles/global.css` — `Cozy Riverbank 24` design tokens, 3 mood themes, stepped-pixel bevel buttons, and responsive layout.
- `web/src/layouts/BaseLayout.astro` — SEO/OpenGraph, sticky navbar, persistent mood & `ID`/`EN` switchers, clickable Si Kodock mascot, footer.
- `web/src/pages/index.astro` — Full-screen V5 Expanded Maple Vale Hero Engine, Swimming Fish River Parade, 5-Biome Explorer, Storybook Feature Rows, Open Roadmap, Wooden Pier Download & Support.
- `web/src/pages/changelog.astro` — Bilingual Release History page.
- `web/src/pages/guide.astro` — Bilingual Quick Start, Cozy Room Multiplayer guide, Smart Notch tips & SmartScreen FAQ.
- `web/DEPLOY_CLOUDFLARE_PAGES.md` — 3-minute Cloudflare Pages deployment guide for `distnc.my.id`.
