# CODOCK — MULTIPLAYER, COZY CO-WORKING, CUSTOM BAIT & FISHING DERBY SPECIFICATION

**Document Type:** Master Brainstorm, Locked Design Decisions & Technical Architecture Specification  
**Status:** Brainstorm Locked — Ready for **Phase M1 (Modul A: Cozy Room MVP)**  
**Companion Documents:** `codock_mvp_specification.md`, `codock_google_integration_specification.md`, `PROJECT_CONTEXT.md`  
**Target Server Infrastructure:** Existing Ubuntu 24 VPS Jakarta (`1 vCPU`, `2 GB RAM` [~450–500 MB free], `25 GB NVMe`, NAT + **Cloudflare Tunnel `wss://`**)

---

## 0. Ringkasan Keputusan Desain yang Sudah Dikunci (Locked Decisions)

| # | Keputusan | Pilihan Final |
|---|---|---|
| 1 | **Tamu di Biome Terkunci** | **Bebas Nongkrong!** Tamu boleh masuk & mancing di biome Host mana saja (termasuk Frostpine Valley) meski belum unlock di save sendiri. Koin tetap normal `1.0×`, tetapi tidak men-skip progres unlock solo permanen di World Map tamu. |
| 2 | **Kapasitas Visual Diorama** | **Host + 3 Tamu** (total **4 karakter terlihat serentak** di diorama `180px`, dengan hingga 8–12 pemain di Room Roster). |
| 3 | **Komunikasi Room** | **6 Cozy Pixel Emotes + Preset Quick Phrases + Ephemeral Custom Message** (maks 80 karakter, muncul sebagai speech bubble & log mini; **100% in-memory, otomatis destroy/musnah saat room selesai — 0 byte di disk!**). |
| 4 | **Koneksi VPS Jakarta** | **Cloudflare Tunnel (`cloudflared`) → `wss://`** (HTTPS/TLS gratis, tembus NAT tanpa beli IP Dedicated, aman dari DDoS). |
| 5 | **Prioritas Implementasi** | **Mulai dari Modul A (Cozy Room MVP)** dulu, sambil menyiapkan fondasi skema untuk **Shared Focus**, **Fishing Derby**, **Supporter Monetization**, dan **Custom Bait Crafting (*Racik Umpan Sendiri*)**. |

---

## 1. Visi, Filosofi & Aturan Emas ("Cozy Ambient Multiplayer")

Codock adalah **productivity & idle fishing companion**, bukan game kompetitif penuh tekanan. Sistem multiplayer dirancang dengan filosofi **"Virtual Co-Working & Mancing Bareng di Tepian Air"** yang santai, sosial, dan tetap menjaga fokus kerja user.

### 5 Aturan Emas Non-Negotiable
1. **100% Opsional & Offline-First:** Pemain solo tanpa internet tetap mendapat 100% pengalaman singleplayer tanpa paksaan mabar.
2. **Cozy & Respectful Communication:** Ada custom chat singkat + quick phrase + emote untuk serunya nongkrong, tetapi **auto-destroy saat room bubar**, rate-limited, dan bisa di-mute 1 klik saat *Deep Work* atau *Meeting Stealth*.
3. **Zero Pay-to-Win & Anti-Exploit:** Baik Supporter Pass maupun Custom Bait bekerja dengan prinsip **Kosmetik / Spesialisasi Trade-Off**, bukan *power creep* bayar-menang. Lomba mancing memakai **Server-Authoritative Catch Rolls**.
4. **Ultra-Lightweight Client & Server:**
   - **Client Codock (Windows):** Tetap pure-Rust CPU renderer, hard binary alpha (`0`/`255`), strict `Cozy Riverbank 24`, **NO `tokio`** (1 background `std::thread` + sync WebSocket `tungstenite` + `mpsc`), target total RAM tetap `< 40 MB` (+2–4 MB saat online).
   - **Server (`codock-server`):** 1 static binary Rust (`axum` + `tokio` + `rusqlite` WAL), konsumsi RAM hanya **15–45 MB** agar sangat lega di sisa ~450 MB RAM VPS Jakarta (`MemoryMax=128M` di systemd).
5. **Meeting Stealth Priority:** Saat `Meeting Stealth` aktif, status otomatis berubah jadi `[Busy / Invisible]`, audio tamu ter-mute total, dan karakter/bubble tamu bisa disembunyikan otomatis.

---

## 2. Daftar Lengkap Kebutuhan & Fitur (5 Modul)

### Modul A — Cozy Room ("Mancing Bareng" / Guest Visit) ⭐ *PRIORITAS PHASE M1*
Fitur inti agar 1 Host + hingga 3 Tamu visual (total 4 orang di layar) bisa mancing & nongkrong bareng di biome Host:

| Fitur | Deskripsi Detail |
|---|---|
| **Create / Join Room** | Buat room dengan kode 6 karakter ramah baca (mis. `PINUS7`, `SALJU4`), pilih **Private (Kode Undangan)** atau **Public Cozy Lobby**, lalu bagikan 1 klik (*Copy Room Code*). |
| **Free Biome Visiting** | Tamu bebas masuk ke biome apa pun milik Host (Cozy Riverbank, Bamboo Mist Gorge, Coral Cove, Maple Vale, Frostpine Valley) walaupun belum membuka biome tersebut di save pribadinya. |
| **Live Paper-Doll Rendering (Host + 3 Tamu)** | Semua karakter tamu dirender langsung di diorama memakai **Paper-Doll Wardrobe asli mereka** (topi, outfit, rambut, kulit, joran Lv.1–5, bobber, perahu) menggunakan `render_angler_paperdoll` yang sudah ada. |
| **Live Fishing State & Catch Broadcast** | Animasi teman (`Waiting`, `Casting`, `Reeling`, `Caught`, `BreakCoffee`) tersinkron real-time. Saat teman menangkap ikan, muncul ikon ikan mini + grade bintang (dan kelak nama **umpan racikan** yang mereka pakai!). |
| **3-Tier Cozy Communication (Ephemeral!)** | 1) **6 Pixel Emotes** (`👋`, `☕`, `🐟`, `❤️`, `🎯`, `✨`)<br>2) **6 Preset Quick Phrases** (*"Semangat kerjanya!"*, *"Izin break kopi dulu"*, *"Wih gede banget!"*, *"Tarik terus!"*, *"Gas fokus 25m!"*, *"GG semuanya!"*)<br>3) **Custom Short Message** (maks 80 karakter, cooldown 2 detik, tampil sebagai speech bubble 5 detik + log mini 12 pesan terakhir di panel Room). **100% Ephemeral (In-Memory Only): langsung musnah begitu room selesai/kosong!** |
| **Guest Hover Tooltip** | Hover karakter teman menampilkan nama, status (*Focusing / Break / Idle*), dan info tangkapan terakhir / racikan umpan aktif. |
| **Room Moderation & Privacy** | Host bisa *Lock Room*, *Regenerate Code*, *Switch Biome*, atau *Kick* tamu. Setiap user punya tombol 1-klik `Mute Chat/Emotes`, `Mute Guest SFX`, dan `Hide Guests in Deep Work`. |

---

### Modul B — Shared Focus Party (*Body Doubling* / Co-Working) *(Phase M2)*
| Fitur | Deskripsi Detail |
|---|---|
| **Free vs Synced Party Timer** | Host dapat memilih *Free Timer* (masing-masing) atau *Synced Party Pomodoro* (25/5, 50/10, atau Custom serentak satu room). |
| **Opt-in Focus Goal** | Opsi centang untuk membagikan 1 baris target kerja ke panel anggota room (otomatis ter-masking `[Focus Session]` saat *Meeting Stealth*). |
| **Shared Cozy Frenzy** | Jika ≥2 pemain menyelesaikan blok fokus bersamaan di room, seluruh room memicu **Party Cozy Frenzy** serentak (dibatasi cooldown anti-spam 1× per 25 menit fokus nyata). |

---

### Modul C — Fishing Derby (*Lomba Mancing*) *(Phase M3–M4)*
| Fitur | Deskripsi Detail |
|---|---|
| **2 Skala Lomba** | **Private Room Derby** (Host mulai lomba 15/30/60 menit di room sendiri) & **Global Scheduled Derby** (lomba terjadwal otomatis di server, mis. tiap 2 jam / *Weekend Cup*). |
| **4 Mode Lomba** | • **Biggest Catch** (1 ikan terberat menang)<br>• **Total Weight** (akumulasi berat selama lomba)<br>• **Species Spotlight** (target 1 spesies spesifik)<br>• **Co-op Community Target** (satu room/server bareng-bareng kejar target total kg → semua menang!). |
| **2 Kelas Tackle (Fair Play + Strategi!)** | • **Classic Equalized Derby:** Statistik Rod/Boat & Umpan disamakan total (100% adil untuk pemula!).<br>• **Open Craft Derby *(setelah Modul E aktif)*:** Pemain boleh membawa **umpan racikan sendiri** untuk beradu strategi menemukan kombinasi paling gacor untuk target ikan & cuaca! |
| **Server-Authoritative Anti-Cheat** | Saat Derby berjalan, server yang me-roll ikan, berat, dan grade berdasarkan interval minimum valid + menyimpan skor ke SQLite WAL. |
| **Hadiah Kosmetik (0% P2W)** | Piala *Dock Decor* (*Bronze / Silver / Gold Derby Cup*), Topi Juara (*Derby Visor / Angler Wreath*), Lencana Journal, + koin wajar. |

---

### Modul D — Custom Bait Crafting (*Racik Umpan Sendiri*) — Future-Proof Scale! *(Phase M3.5 / Feature 27+)*
Fitur brilian yang membawa rasa memancing realistis (*essen / pelet / umpan racikan* Nusantara) ke Codock dan membuat mabar & lomba jadi jauh lebih seru dan strategis!

#### Konsep Gameplay ("3-Slot Bait Alchemy")
Pemain dapat meracik umpan di **Tackle Bench → Tab `MIX` (Racik Umpan)** dan menamainya sendiri (mis. *"Pelet Yuzu Malam"*, *"Essen Udang Hujan"*):

| Slot Racikan | Contoh Bahan (Diperoleh dari Mancing / Shop / Foraging) | Efek Realistis ke Simulasi Ikan |
|---|---|---|
| **1. Base (Dasar Umpan)** | *Pelet Lumut*, *Adonan Jagung*, *Cacing Kering*, *Udang Halus*, *Roti Madu* | Menentukan **Zona Kedalaman** (`Surface`, `Midwater`, `Bottom`) & kecepatan gigit dasar (*bite rate*). |
| **2. Aroma / Essen (Scent)** | *Minyak Yuzu*, *Essen Pandan*, *Ekstrak Terumbu*, *Aroma Maple*, *Sari Kunang* | Meningkatkan afinitas pada **keluarga spesies tertentu** (mis. *Trout/Char*, *Koi/Carp*, *Crustacean/Eel*, *Mythic*) dan sedikit memengaruhi distribusi berat! |
| **3. Additive / Binder (Pengikat)** | *Bubuk Kerang*, *Garam Karang*, *Pebble Kilau*, *Madu Hutan*, *Serbuk Salju* | Memberi **sinergi Cuaca & Waktu** (mis. +efektif saat *Misty* / *CozyRain* / *Night*) & menentukan jumlah pakai (*charges*, mis. 5–10 lemparan). |

#### Kenapa Ini Seru Banget Saat Multiplayer (Tapi Tetap Anti-P2W!)?
- **Setiap Pemain Punya "Racikan Andalan" Berbeda:** Di room **Frostpine Valley** yang sama, Pemain A meracik *Udang Halus + Minyak Yuzu + Pebble Kilau* (spesialis berburu **Aurora Trout** & **Winter Grayling** saat kabut malam), sementara Pemain B meracik *Pelet Lumut + Cacing Kering* (gigitan cepat untuk **Snow Smelt** & **Glacier Crayfish**).
- **Trade-Off Realistis (Zero Power Creep!):** Setiap racikan bekerja dengan **budget bobot seimbang (*Zero-Sum Specialization*)**:
  - Menaikkan peluang ikan besar/langka atau spesies tertentu → otomatis sedikit menurunkan kecepatan gigit atau peluang ikan kecil (total expected coin/menit tetap di kisaran `1.0×–1.15×` yang adil!).
- **Social Discovery ("Resep Rahasia"):** Saat teman mendapat ikan Trophy/Mythic di room, broadcast tangkapannya ikut menampilkan **nama umpan racikannya** (mis. *"Budi caught Aurora Trout 2.4kg ★★★ using 'Yuzu Kabut'!"*), sehingga teman-teman jadi penasaran & saling tukar resep di room!

#### Persiapan Arsitektur Sejak Phase M1 (Agar Zero Rework Nanti!)
Supaya nanti saat fitur Racik Umpan dibangun kita **tidak perlu merombak save file, protokol WebSocket, maupun server Derby**, sejak hari pertama kita siapkan kontrak data berikut:
1. **Di `SaveData` (`src/core/state.rs`):** Siapkan slot masa depan `#[serde(default)] pub custom_baits: Vec<CustomBaitRecipe>` & `active_bait_id: String` (format `"bait_worm"` untuk umpan preset lama, atau `"custom:<uuid>"` untuk umpan racikan!).
2. **Di `src/core/fishing.rs`:** Pisahkan parameter umpan menjadi struct **`BaitEffectProfile`**:
   ```rust
   pub struct BaitEffectProfile {
       pub speed_reduction: f64,       // -0.25..+0.25 (trade-off kecepatan gigit)
       pub luck_bonus: f64,            // bonus rarity
       pub weight_bias: f64,           // -0.15..+0.30 (kecenderungan ikan besar)
       pub preferred_zone: Option<WaterZone>, // Surface | Midwater | Bottom
       pub affinity_tags: Vec<String>, // mis. ["trout", "mist", "night", "yuzu"]
       pub display_name: Option<String>,
   }
   ```
   Untuk umpan preset saat ini (`Worm`, `Moss`, `Firefly`, `Star`), cukup di-mapping langsung ke `BaitEffectProfile` yang sama!
3. **Di Protokol WebSocket (`src/net/protocol.rs` & `codock-server`):**
   - `ReportCozyCatch` dan `DerbyRequestCatch` sudah menyertakan field opsional `bait_summary: Option<BaitNetworkSummary>` (`name`, `base_id`, `scent_id`, `additive_id`).
   - Untuk *Open Craft Derby* di server nanti, `codock-server` memvalidasi komponen `(base_id, scent_id, additive_id)` dari tabel resep resmi server (client tidak boleh mengirim angka luck mentah → **100% anti-cheat!**).

---

## 3. Analisis Lengkap Efek & Dampak ke Seluruh Sistem Codock

### 3.1 Efek ke Visual Diorama (`180×90` & `180×135`) — Peta Slot `Host + 3 Tamu` (4 Karakter)
Karena kanvas diorama lebar `180px`, posisi **3 Slot Tamu** dirancang khusus untuk **semua 5 biome** agar rapi, punya kedalaman Z-order, dan **tidak menutupi satwa pettable (`Si Kodock`, `Deer`, `Fox`, `Capybara`, `Shima-Enaga`)**:

| Biome | Host (Utama) | Tamu #1 (Kiri / Seberang) | Tamu #2 (Tengah / Pier) | Tamu #3 (Latar / Samping) | Aturan Z-Order & Flip |
|---|---|---|---|---|---|
| **Cozy Riverbank** (`180×90`) | Perahu tengah (`x=56, y=26`) | Perahu kiri (`x=14, y=28`) | Duduk tepi dermaga (`x=122, y=20`) | Perahu jauh kiri-tengah (`x=34, y=22`) | Tamu #3 di belakang Host; Si Kodock di batu kiri tetap bebas klik! |
| **Bamboo Mist Gorge** (`180×90`) | Perahu tengah (`x=64, y=26`) | Perahu kiri (`x=18, y=28`) | Duduk batu kanan (`x=124, y=32`) | Duduk batu kiri (`x=4, y=34`, flip kanan) | Kabut 4-lapis melayang lembut di depan/belakang tamu. |
| **Coral Cove** (`180×90`) | Tebing kanan (`x=110, y=14`) | Batu karang kiri (`x=12, y=18`, flip kanan) | Batu tengah-kiri (`x=36, y=16`, flip kanan) | Sisi belakang tebing kanan (`x=136, y=14`) | Semua bank-seated tanpa perahu; zona koral bawah air tetap bersih! |
| **Maple Vale** (`180×135`) | Perahu danau tengah-kiri (`x=62, y=72`) | Perahu kanan-tengah (`x=102, y=76`) | Duduk tepi api unggun (`x=118, y=76`) | Perahu jauh kiri (`x=28, y=74`, flip kanan) | Promenade Rusa & Rubah di `y=55..68` 100% tidak terhalang! |
| **Frostpine Valley** (`180×135`) | Cedar log kanan (`x=114, y=65`) | Tepian salju kiri (`x=16, y=54`, flip kanan) | Tepian salju tengah-kiri (`x=46, y=54`, flip kanan) | Tepi kanan-belakang dekat pinus (`x=144, y=62`) | Capybara (`x=35, y=90`) & Shima-Enaga (`x=135, y=31`) tetap 100% bebas klik! |

- **Speech Bubble Ephemeral & Emote:** Muncul mungil di atas kepala karakter (maks 2 baris mini-font / 1 ikon `12×12`), otomatis memudar/hilang setelah 5 detik, tetap 100% hard binary alpha (`0`/`255`).
- **Efek ke Smart Notch:** Di mode Notch terlipat, tidak menggambar 4 karakter agar tidak sempit; cukup menampilkan mini badge `👥 4` + titik indikator jika ada pesan/emote baru.

### 3.2 Efek ke Ekonomi, Progresi & Anti-Exploit
- **Tamu di Biome Terkunci:** Dapat koin 1.0× normal & ikut skor Derby, **tetapi** tidak otomatis membuka perjalanan solo permanen ke biome tersebut sebelum tamu menyelesaikan bab Journal terkait (opsional: spesiesnya boleh tercatat sebagai *"Guest Sighting"* di Fishpedia tanpa membuka chapter).
- **Anti-Spam & Anti-Cheat:**
  - Rate limit: Chat maks 1 pesan / 2 detik (maks 80 karakter), Emote maks 1 / 3 detik, Room Create maks 3 / menit per IP.
  - Ephemeral Chat: Tidak pernah ditulis ke SQLite/log file → 0 pertumbuhan disk di VPS dan 0 risiko kebocoran history chat.
  - Derby Anti-Cheat: Server mengecek `now - last_catch_at >= min_catch_secs` dan melakukan roll penuh di backend.

### 3.3 Efek ke Audio & Pengalaman Fokus
- **Spatial Ducking:** SFX lempar kail/tangkapan tamu diputar lebih lembut (`45%` volume) dengan stereo panning sesuai posisi kiri/kanan mereka di diorama.
- **Zero Gangguan Saat Fokus:** Toggle `Mute Guest SFX` dan `Hide Room Chat in Deep Work` aktif 1 klik; `Meeting Stealth` langsung menonaktifkan semua suara & menyembunyikan status kita.

### 3.4 Efek ke UI & Navigasi (`360×240` Expanded)
- **Tetap 6 Pillar Bersih:** Fitur Multiplayer masuk rapi sebagai sub-tab baru di **`WORLD`** (atau ikon `👥 PARTY` di sub-navigasi `WORLD`: `SPOTS | JOURN | BUNDL | DEX | PARTY`) — plus 1 tombol mini `[👥]` di Peek Hover Quick-Bar saat sedang dalam Room agar bisa kirim Emote / Quick Chat tanpa harus expand dashboard penuh!

### 3.5 Efek ke Performa Client & VPS Jakarta (`1 vCPU / 2 GB RAM`)
| Metrik | Client Codock (Windows) | Server `codock-server` (VPS Jakarta) |
|---|---|---|
| **Tambahan RAM** | **+2–4 MB** (total ~18–20 MB) | **~15–45 MB** (dibatasi `MemoryMax=128M`, aman di sisa ~450 MB!) |
| **Tambahan CPU** | **< 0.2%** (event-driven `std::thread`) | **< 5%** untuk 500–1.000 user serentak |
| **Ukuran Binary** | **+250–350 KB** (`tungstenite`) | **~4–6 MB** (1 static binary `x86_64-unknown-linux-musl`) |
| **Storage Ephemeral Chat** | **0 Byte** (hilang saat keluar room) | **0 Byte** (hilang saat room kosong) |
| **Bandwidth** | **< 1.5 KB/menit** per user | **< 2 Mbps** untuk 1.000 user aktif |

---

## 4. Arsitektur Teknis (`codock-server` + Client `src/net/`)

### 4.1 Diagram Sistem & Cloudflare Tunnel (`wss://`)
```mermaid
flowchart LR
    subgraph Clients["Desktop Clients (Pure Rust, NO tokio)"]
        H["Codock Host\nstd::thread WS"]
        G1["Guest #1\nstd::thread WS"]
        G2["Guest #2\nstd::thread WS"]
        G3["Guest #3\nstd::thread WS"]
    end

    subgraph CF["Cloudflare Edge (Gratis)"]
        TUN["Cloudflare Tunnel (cloudflared)\nwss://mp.yourdomain.com"]
    end

    subgraph VPS["VPS Jakarta (Ubuntu 24, 1 vCPU, 2 GB RAM)"]
        SRV["codock-server (Rust axum, ~25 MB RAM)\nIn-Memory Room Hub + Ephemeral Chat + Derby Engine"]
        DB[("SQLite WAL\ncodock_mp.db (Players, Derbies, Tiers)")]
    end

    H <-->|"WSS JSON"| TUN
    G1 <-->|"WSS JSON"| TUN
    G2 <-->|"WSS JSON"| TUN
    G3 <-->|"WSS JSON"| TUN
    TUN <-->|"127.0.0.1:8080"| SRV
    SRV <--> DB
```

### 4.2 Struktur Folder Repository (Terpisah Bersih)
```text
d:\projects\codock\
├── Cargo.toml                      # Client Windows (tetap ultra-lean, NO tokio!)
├── src/
│   ├── net/                        # [BARU - Phase M1] Modul client multiplayer
│   │   ├── mod.rs                  # Background std::thread + mpsc NetHandle
│   │   ├── protocol.rs             # ClientMsg / ServerMsg (v1 JSON + bait/tier hooks)
│   │   └── room.rs                 # Guest slots (up to 3 visible), ephemeral chat buffer, bubbles
│   └── ...
└── server/                         # [BARU - Phase M1] Binary server Rust khusus VPS Linux
    ├── Cargo.toml                  # axum, tokio (minimal), rusqlite (bundled), serde, rand
    ├── src/
    │   ├── main.rs                 # HTTP /health + WS /ws + webhook stub
    │   ├── protocol.rs             # Exact mirror protokol JSON v1
    │   ├── hub.rs                  # Room lifecycle, Host+3 visual slot manager, Ephemeral Chat
    │   ├── derby.rs                # [Phase M3] Server-authoritative Derby + Bait profile validator
    │   └── db.rs                   # SQLite WAL (players, tier, derbies, rewards)
    └── deploy/
        ├── codock-server.service   # Systemd service (MemoryMax=128M, Restart=always)
        └── DEPLOY_VPS.md           # Panduan cross-compile + upload + setup cloudflared
```

### 4.3 Protokol WebSocket JSON (`v1` — Future-Proof untuk Chat, Bait & Derby)

**Client → Server (`ClientMsg`):**
```jsonc
// 1. Handshake
{ "type": "hello", "protocol": 1, "player_id": "uuid-or-google-sub", "nickname": "Zufar", "appearance": { /* Paper-Doll + Rod + Boat + Bobber */ }, "client_version": "0.4.0" }

// 2. Room Management
{ "type": "create_room", "biome_id": "frostpine_valley", "is_public": false, "max_members": 8 }
{ "type": "join_room", "room_code": "SALJU4" }
{ "type": "leave_room" }
{ "type": "host_switch_biome", "biome_id": "maple_vale" }
{ "type": "host_kick", "target_player_id": "..." }

// 3. Live Pose & Catch (sudah siap field bait_name untuk Modul D!)
{ "type": "update_pose", "fishing_phase": "Waiting", "is_focusing": true, "public_goal": "Refactor API", "appearance": { /* ... */ } }
{ "type": "report_catch", "fish_id": "fish_aurora_trout", "weight_g": 1820, "grade": 3, "bait_name": "Pelet Yuzu Malam" }

// 4. 3-Tier Ephemeral Communication (auto-destroy saat room bubar!)
{ "type": "send_emote", "emote_id": "coffee" }
{ "type": "send_quick_phrase", "phrase_id": "nice_catch" }
{ "type": "send_chat", "text": "Gede banget ikannya bro!" } // max 80 chars, in-memory only!

// 5. [Phase M3 Ready] Derby Request (server-authoritative + custom bait formula validation)
{ "type": "derby_request_catch", "tournament_id": "derby_01", "bait_formula": { "base": "shrimp", "scent": "yuzu", "additive": "glow_pebble" } }
```

**Server → Client (`ServerMsg`):**
- `welcome { session_id, server_time_unix, player_tier, active_public_rooms[] }`
- `room_snapshot { room_code, host_id, biome_id, members[], visible_guest_ids[3], recent_chat[] }`
- `member_joined { member }` / `member_left { player_id }` / `room_biome_changed { biome_id }`
- `member_pose { player_id, fishing_phase, is_focusing, public_goal, appearance }`
- `member_catch { player_id, fish_id, weight_g, grade, bait_name? }`
- `member_emote { player_id, emote_id }` / `member_chat { player_id, nickname, text, phrase_id? }`
- `room_closed { reason }` *(client langsung wipe buffer chat lokal!)*

### 4.4 Skema Database Server (`codock_mp.db` — SQLite WAL)
> **Catatan Privasi:** Tidak ada tabel `chat_messages`! Seluruh custom chat hidup hanya di `VecDeque<EphemeralMsg>` (maks 12 pesan per room) di RAM `hub.rs` dan otomatis di-`drop()` saat room kosong/tutup.

```sql
CREATE TABLE players (
    player_id TEXT PRIMARY KEY,
    auth_provider TEXT NOT NULL DEFAULT 'guest', -- 'guest' | 'google'
    nickname TEXT NOT NULL,
    tier TEXT NOT NULL DEFAULT 'free',           -- 'free' | 'supporter' (Monetization-ready!)
    tier_expires_at INTEGER DEFAULT 0,
    created_at INTEGER NOT NULL,
    last_seen_at INTEGER NOT NULL
);

CREATE TABLE tournaments (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL,           -- 'private' | 'global'
    mode TEXT NOT NULL,           -- 'biggest' | 'total_weight' | 'species' | 'coop'
    tackle_class TEXT NOT NULL,   -- 'equalized' | 'open_craft'
    biome_id TEXT NOT NULL,
    target_fish_id TEXT,
    starts_at INTEGER NOT NULL,
    ends_at INTEGER NOT NULL,
    status TEXT NOT NULL
);

CREATE TABLE tournament_entries (
    tournament_id TEXT NOT NULL,
    player_id TEXT NOT NULL,
    nickname TEXT NOT NULL,
    best_weight_g INTEGER NOT NULL DEFAULT 0,
    total_weight_g INTEGER NOT NULL DEFAULT 0,
    catch_count INTEGER NOT NULL DEFAULT 0,
    last_catch_at INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (tournament_id, player_id)
);
```

---

## 5. Strategi Monetisasi & Keberlanjutan VPS ("Supporter / Club Pass")

Agar biaya VPS bulanan tertutup dengan sehat **tanpa kena jebakan *Empty Lobby Trap***:

| Tier | Hak Akses Multiplayer & Sosial | Dampak Ekonomi / Luck |
|---|---|---|
| **Free Tier** *(Gratis Selamanya — juga aktif penuh selama Open Beta Phase M1–M2!)* | • **Join room siapa saja 100% GRATIS**<br>• Create Cozy Room (Host + 3 tamu)<br>• Ikut Global Scheduled Derby gratis<br>• 6 Emote dasar + Quick Phrases + Ephemeral Chat | `1.0×` Normal (0% P2W) |
| **Supporter / Club Pass** *(Aktifkan nanti saat user mulai ramai — Rp 15–25rb/bln atau \$2–3/bln / Steam DLC)* | • Kode Room Permanen untuk tim/komunitas Discord & kapasitas roster besar (hingga 12 orang)<br>• Host Private Room Derby & Custom Derby Mode sesuka hati<br>• Pack Emote Ekstra, Badge Supporter, Frame Nameplate & Piala/Decor Sosial Eksklusif | `1.0×` Normal (0% P2W) |

- **Unit Economics VPS Jakarta:** 1 VPS (~Rp 80–100rb/bulan) menampung 500–1.000+ user online. Cukup **5–10 Supporter** sudah menutup 100% biaya VPS + profit!
- **Payment Integration Ready:** Cukup 1 endpoint webhook di `codock-server` (`/webhooks/supporter`) yang mendukung **Trakteer / Saweria / LemonSqueezy / Paddle** untuk meng-update kolom `players.tier = 'supporter'` + `tier_expires_at`.

---

## 6. Roadmap Implementasi Bertahap

1. **Phase M1 — Modul A: Cozy Room MVP *(Target Pertama!)***
   - Buat project `server/` (`codock-server`) dengan Room Hub, Host + 3 Tamu visual, Free Biome Visiting, 6 Emotes + 6 Quick Phrases + Ephemeral Custom Chat (auto-destroy!), siap deploy via Cloudflare Tunnel (`wss://`) ke VPS Jakarta.
   - Buat `src/net/` di client Codock (1 `std::thread` sync WebSocket, zero `tokio`), render hingga 3 karakter tamu di **semua 5 biome** (pakai Paper-Doll asli mereka!), panel `WORLD → PARTY`, + tombol mini chat/emote di Peek Quick-Bar.
   - Siapkan struct extensible `BaitEffectProfile` & field `tier` di schema sejak awal agar zero rework!
2. **Phase M2 — Modul D: Custom Bait Crafting (*Racik Umpan Sendiri*)**
   - Tab `MIX` di Tackle Bench: 3 slot (*Base + Aroma/Essen + Additive*), sistem trade-off realistis, nama umpan custom tampil saat broadcast tangkapan di Cozy Room!
3. **Phase M3 — Modul B: Shared Focus Party (*Body Doubling*)**
   - Synced Party Pomodoro + Opt-in Focus Goal + Shared Cozy Frenzy.
4. **Phase M4 — Modul C: Fishing Derby (*Lomba Mancing*) + Supporter Pass**
   - Private & Global Derby (*Equalized* & *Open Craft* pakai racikan umpan!), server-authoritative roll, SQLite leaderboard, Piala Dock Decor, + aktivasi webhook Supporter Pass.

---

## 7. Checklist Pra-Eksekusi Phase M1
- [ ] Pastikan domain/subdomain Cloudflare sudah siap diarahkan ke `cloudflared` di VPS `allo` (`1 vCPU / 2 GB RAM`).
- [ ] Siapkan Swap 1 GB di VPS Ubuntu 24 + `MemoryMax=128M` di systemd service.
- [ ] Cross-compile `codock-server` di luar VPS (GitHub Actions / PC lokal) sebelum upload.
- [ ] Mulai eksekusi **Phase M1 (Modul A: Cozy Room MVP)** begitu kamu bilang **"gas M1"**!
