# Feature 27 — Cozy Room Multiplayer (Phase M1: Modul A) & Standalone VPS Server

> **Milestone:** Phase M1 (Modul A — Cozy Room MVP)  
> **Status:** Complete (Desktop Client + Standalone `codock-server` + VPS Deploy Pipeline)  
> **Master Specification:** [`codock_multiplayer_specification.md`](../../codock_multiplayer_specification.md)

---

## 1. Overview & User Value

Feature 27 brings **zero-stress, opt-in Cozy Room Multiplayer** to Codock while preserving 100% of Codock's ultra-lightweight desktop architecture (`< 40 MB` RAM, NO `tokio` in desktop client, strict `Cozy Riverbank 24` palette, and 100% Fair-Play `1.0×` rewards):

- **Host + 3 Tamu Simultaneously Visible (`4 Players Total`):** Up to 4 real anglers fish side-by-side on the live `180×90` / `180×135` diorama across **all 5 biomes**, complete with each player's 8-slot Paper-Doll Wardrobe, Rod Lv.1–5, Boat Lv.1–3, Custom Bobber, live fishing animation phase, catch pop-up sprites, pixel emotes, and ephemeral speech bubbles. Full room roster scales up to **8–12 members**.
- **Free Biome Visiting (*Bebas Mampir ke Biome Host*):** Guests can freely join and fish in ANY biome hosted by the Host (including `Maple Vale` or `Frostpine Valley`) even if not yet unlocked in their own save, earning standard `1.0×` fish/coins **without** bypassing their personal World Map / Journal progression.
- **3-Tier Ephemeral Room Communication (100% RAM-Only, Auto-Destroy):**
  1. **6 Cozy Pixel Emotes** (`wave`, `coffee`, `fish`, `heart`, `focus`, `sparkle`) rendered as crisp `13×12` pixel badges above the character.
  2. **6 Preset Quick Phrases** (`focus_go`, `coffee_break`, `nice_catch`, `keep_going`, `hello_all`, `gg_session`) localized automatically in EN/ID.
  3. **Custom Short Messages** (max 80 chars, 1.5s rate limit, 5-second speech bubble above the character + 12-message room feed).
  - **ZERO Disk / SQLite Persistence:** All room chat lives strictly in RAM and is destroyed immediately when the room empties or closes.
- **Future-Proof Scaling Hooks Already Built-In:**
  - **Phase M2 Custom Bait Alchemy (*Racik Umpan Sendiri*):** `BaitEffectProfile` (`src/core/fishing.rs`) and `BaitNetworkSummary` (`protocol.rs`) already carry optional `base_id`, `scent_id`, and `additive_id` metadata on catches with zero future wire-format breakage.
  - **Fishing Derby & Supporter Club Ready:** `server/src/db.rs` already provisions `players.tier`, `players.tier_expires_at`, `tournaments`, and `tournament_entries` tables.

---

## 2. Module Ownership & Maintenance Boundaries ("DO NOT BREAK" Guide)

To ensure future features (Custom Bait Crafting, Shared Focus Buff, Fishing Derby, Monetization) **never collide with or break** Multiplayer or Core Solo Gameplay, follow these strict boundaries:

| Area | Owning Files | Strict Invariant / DO NOT BREAK |
|---|---|---|
| **Wire Protocol (v1)** | `src/net/protocol.rs` ↔ `server/src/protocol.rs` | **MUST stay in 1:1 wire-format sync!** Every newly added struct field MUST carry `#[serde(default)]` so older clients/servers stay compatible. Never remove or rename existing `#[serde(tag = "type")]` enum variants. |
| **Desktop WebSocket Thread** | `src/net/mod.rs` | **STRICTLY NO `tokio` in root `Cargo.toml`!** Uses a single sync `std::thread` + `tungstenite` (`handshake`, `rustls-tls-webpki-roots`) + `mpsc` channels + 25ms socket read timeout + exponential backoff reconnect (2s→4s→8s→15s). |
| **Client Room State & Chat** | `src/net/room.rs` | `ephemeral_chat` MUST NEVER be serialized into `SaveData` or SQLite. `clear_room()` MUST wipe `ephemeral_chat`, `members`, `room_biome`, and `local_bubble` atomically. |
| **Free Biome Visiting** | `src/core/state.rs` (`active_biome()` vs `home_biome()`) | `active_biome()` returns `mp.room_biome` when in a room, falling back to `save.active_biome`. NEVER mutate `save.active_biome` or `save.unlocked_biomes` when applying `RoomSnapshot` or `RoomBiomeChanged`! Only Host calling `sail_to_biome()` sends `HostSwitchBiome`. |
| **Future Custom Bait Hook** | `src/core/fishing.rs` (`BaitEffectProfile`) | Keep `BaitEffectProfile::to_network_summary()` populating `BaitNetworkSummary`. Phase M2 Custom Bait Mixing only needs to extend `BaitEffectProfile::from_equipped_id(...)` and plug bonuses into `effective_weights_biome` / `compute_catch_interval_ext`. |
| **4-Player Diorama Renderer** | `src/renderer/multiplayer.rs` + `src/renderer/wardrobe.rs` (`render_angler_paperdoll_ext`) | Every pixel MUST clip vertically to `[min_y, max_y)` and preserve **strict hard binary window alpha (`0` or `255`)**. Never write `#000000`. Respect `state.should_hide_mp_guests()` and `mp_mute_chat`. |
| **Diorama Integration Calls** | `src/renderer/scene.rs`, `maple_vale.rs`, `frostpine_valley.rs`, `notch_ui.rs` | Keep `multiplayer::render_room_guests(...)` + `render_local_chat_and_emote(...)` invoked right after the local player's angler/bobber/splash pass so guests and speech bubbles sit in the exact shoreline depth layer. |
| **UI & Win32 Input/Clipboard** | `src/renderer/ui.rs` (`WorldSubView::Party`, `render_world_party_pane`), `src/renderer/icons.rs` (`MiniIcon::Party`), `src/platform/windows.rs` (`pump_net`, `copy_text_to_clipboard`) | `handle_expanded_shortcut()` MUST stay disabled while `state.mp.focused_input.is_some()`. Always call `pump_net()` alongside `pump_updater()` in `WM_TIMER` and click/Enter handlers. |
| **Standalone Server Crate** | `server/` (`Cargo.toml`, `src/main.rs`, `src/hub.rs`, `src/db.rs`, `src/protocol.rs`) | Kept as a **separate Cargo workspace** from root `Cargo.toml` so `tokio` & `axum` NEVER leak into the Windows desktop binary! `server/src/db.rs` MUST NEVER add a `room_chat` table (ephemeral guarantee). |

---

## 3. Guest Anchor Coordinates Table (All 5 Biomes)

Defined in [`src/renderer/multiplayer.rs`](../../src/renderer/multiplayer.rs) (`guest_anchors(biome)`). All coordinates are local to `(ox, base_y)` and deliberately clear the Host Angler, Si Kodock, Maple Vale Deer/Fox, and Frostpine Capybara/Shima-Enaga:

| Biome | Dimensions | Guest Slot 0 | Guest Slot 1 | Guest Slot 2 |
|---|---|---|---|---|
| **Cozy Riverbank** | `180×90` | Right dock `(112, 23)` face L, bank | Far-left boat `(8, 29)` face R, boat | Far-right boat `(140, 31)` face L, boat |
| **Bamboo Mist Gorge** | `180×90` | Right bank `(116, 25)` face L, bank | Left river boat `(10, 30)` face R, boat | Far-right boat `(140, 31)` face L, boat |
| **Coral Cove** | `180×90` | Left sand bank `(12, 14)` face R, bank | Center-left boat `(48, 14)` face R, boat | Right cliff `(140, 15)` face L, bank |
| **Maple Vale** | `180×135` | Left autumn bank `(34, 61)` face R, bank | Center-left boat `(56, 71)` face R, boat | Right maple bank `(130, 63)` face L, bank |
| **Frostpine Valley** | `180×135` | Left snow bank `(48, 66)` face R, bank | Far-right snow `(142, 68)` face L, bank | Upper-left perch `(16, 56)` face R, bank |

---

## 4. Persistence & Backward Compatibility

All new settings live in `SettingsData` (`src/core/state.rs`) with `#[serde(default)]` so existing `save.json` files upgrade seamlessly:
- `mp_nickname` (default `"Angler"`)
- `mp_server_url` (default `"wss://codock.distnc.my.id/ws"` — auto-connects on `WORLD → PARTY` open or 1-click Create/Join Room; custom LAN/self-host URL remains editable via the `[LAN]` toggle!)
- `mp_guest_id` (auto-generated random hex ID on first launch if empty; Google email identity used automatically when signed in)
- `mp_hide_guests_deep_work` (default `false`)
- `mp_mute_chat` (default `false`)
- `mp_mute_guest_sfx` (default `false`)

**Server SQLite (`server/data/codock_mp.db`):**
- WAL mode (`PRAGMA journal_mode = WAL;`)
- Tables: `players` (includes `tier`, `tier_expires_at`), `tournaments`, `tournament_entries`
- **No chat table exists anywhere.**

---

## 5. VPS Deployment & CI Pipeline

- **GitHub Actions Linux x64 Build:** [`.github/workflows/server_build.yml`](../../.github/workflows/server_build.yml) builds `codock-server` on `ubuntu-latest` so the 1 vCPU / 2 GB RAM Jakarta VPS never has to compile Rust.
- **Systemd Service Guard:** [`server/deploy/codock-server.service`](../../server/deploy/codock-server.service) binds `127.0.0.1:8080` (never touches existing Streamlit on port `8501`), enforces `MemoryHigh=96M` / `MemoryMax=128M` / `CPUQuota=50%`, and protects OS paths.
- **Full Step-by-Step Guide:** [`server/deploy/DEPLOY_VPS.md`](../../server/deploy/DEPLOY_VPS.md) (including Cloudflare Tunnel `wss://` setup).

---

## 6. Automated Tests & Visual Previews

- **Server Unit Tests (`server/`):**
  - `hub::tests::test_room_host_plus_3_guests_and_ephemeral_chat_auto_destroy`
  - `hub::tests::test_host_controls_bait_catch_and_quick_phrase`
- **Desktop Client Unit Tests (`src/main.rs`):**
  - `tests::test_feature27_multiplayer_cozy_room_guests_ephemeral_chat_and_hard_alpha` (verifies Free Biome Visiting, Host + 3 Guests hard binary alpha across ALL 5 biomes, ephemeral chat auto-wipe, `BaitEffectProfile` -> `BaitNetworkSummary`, Privacy Guards, and `WORLD -> PARTY` Lobby + Active Room UI).
- **Headless Visual Previews (`--dump-preview`):**
  - `preview/rust_mp_frostpine_4players_2x.png`
  - `preview/rust_mp_riverbank_4players_2x.png`
  - `preview/rust_tab_world_party_lobby_2x.png`
  - `preview/rust_tab_world_party_room_2x.png`

---

## 7. Next Roadmap Extension Points (Zero Rework)

1. **Phase M2 — Custom Bait Alchemy (*Racik Umpan Sendiri*):** Add 3-slot Base + Scent + Additive crafting in `BAG -> CRAFT`, extend `BaitEffectProfile` weights, and display custom bait names inside `render_guest_catch_popup` via the already-synced `BaitNetworkSummary`.
2. **Phase M3 — Shared Focus Co-Op & Cozy Fishing Derby:** Add server-coordinated Pomodoro sync + weekend Derby scoring on top of the existing `tournaments` & `tournament_entries` SQLite tables in `server/src/db.rs`.
3. **Optional Supporter / Club Pass:** Toggle cosmetic club perks via the already-present `players.tier` / `players.tier_expires_at` columns while keeping core Cozy Room multiplayer 100% Free & Fair-Play.
