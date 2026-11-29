# Codock — Fishing Journey, Story Quests, Cozy Bundles & DLC Expansion Specification

> **Document Version:** 1.0  
> **Date:** 2026-11-28  
> **Status:** Approved Design Specification (Output of `/grill-me` Design Alignment)  
> **Target Release Model:** Steam Buy-to-Play (~Rp 40.000 / ~$2.99–$3.99 USD) — Base Game includes 4 complete Biomes + expandable Free/DLC *Expedition Postcard* architecture  
> **Companion Docs:** [PROJECT_CONTEXT.md](PROJECT_CONTEXT.md), [codock_mvp_specification.md](codock_mvp_specification.md), [codock_google_integration_specification.md](codock_google_integration_specification.md)

---

## 1. Executive Vision & Core Design Pillars

Codock has evolved from a cozy taskbar Pomodoro companion into a rich 4-biome pixel-art desktop fishing world (**36 native fish species**, 5 rods, 3 boats, 3 baskets, 4 baits, crafting, modular paper-doll wardrobe, interactive archipelago map, and procedural audio). To elevate the fishing loop from an open sandbox into an emotionally memorable, **Stardew Valley–inspired journey** while preserving Codock's **zero-stress productivity soul**, this specification defines:

1. **The Old Angler's Journal (Guided 4-Chapter Main Story):** A gentle, letter-driven journey curated by Grandpa's fishing journal and delivered by **Si Kodock**, guiding players progressively across all 4 Base Biomes (`Cozy Riverbank → Bamboo Mist Gorge → Coral Cove → Maple Vale`) to a heartfelt Base Game ending (**"Keeper of Codock Island"**).
2. **Cozy Bundles (Manual Donation ala Stardew Valley Community Center):** 4 biome-themed donation bundles where players **manually choose** whether to lock, donate, or sell caught fish & materials—turning rare catches and the `[LOCK]` bag mechanic into meaningful, rewarding choices.
3. **Fishpedia Habitat Clues (Cozy Exploration Depth):** Undiscovered fish silhouettes display gentle habitat hints (Time of Day, Weather, Bait/Luck affinity) so players enjoy solving *"how to catch this Mythic fish"* puzzles without stressful failure minigames.
4. **Expedition Postcard DLC Architecture (Future-Proof, 0% Pay-to-Win):** A clean, respectful product & code contract allowing future **Free Base Biomes** OR **Paid Steam DLC Maps** (`BiomeAccess::DlcEntitlement`) as self-contained side-stories with strict **`1.0×` economy parity** and **separate 100% Base Game completion**.

### Non-Negotiable Codock Guardrails
- **Zero-Stress Productivity First:** Active Focus timers are NEVER interrupted by story pop-ups, quests NEVER expire or fail, fish NEVER escape on missed clicks, and Meeting Stealth suppresses all letter/quest cues cleanly.
- **100% Complete Base Game (No Paywalls):** All 4 current biomes, the full Main Story ending, all mechanical upgrades (Rod Lv.1–5, Boat Lv.1–3, Basket Lv.1–3, all 3 Charms), and `Base 100%` Fishpedia/Achievements are 100% completable in the Base Game.
- **Strict Technical & Art Budget:** Pure Rust CPU `Framebuffer`, strict `Cozy Riverbank 24` palette, hard binary outer window alpha (`0` or `255`), `#[serde(default)]` backward-compatible saves, zero extra Cargo crates, and `< 20 MB` working set RAM.

---

## 2. Narrative Design — *"The Old Angler's Journal"*

### 2.1 Premise & Tone
- **Setting:** **Codock Island** and the **Eastern Maple Strait**—a quiet archipelago once charted by the player's late grandfather, a calm craftsman and angler who believed *"a steady mind catches the rarest wonders."*
- **Guide & Courier:**
  - **Grandpa's Journal (*Jurnal Kakek*):** Handwritten-style short notes (2–4 concise lines) tucked between map pages and drifting **Message Bottles (`loot_bottle`)**.
  - **Si Kodock:** The loyal riverbank frog who acts as the cozy courier—hopping in with folded notes whenever a Chapter milestone completes.
- **Tone Guidelines:** Warm, grounded, brief (readable in 5 seconds during a Pomodoro Break), zero wall-of-text dialogue trees, fully localized in **English (`Locale::En`)** and **Indonesian (`Locale::Id`)**.

### 2.2 Complete Base-Game Story Letters (5 Letters)

| Letter ID | Trigger | Title (EN / ID) | Concise Letter Text (EN / ID) |
|---|---|---|---|
| `letter_ch1_intro` | New game start (or retro-unlocked on existing saves) | **Grandpa's Old Pier** / *Dermaga Tua Kakek* | **EN:** *"If you found this journal by the pines, the old skiff is yours. Focus gently, let the line drift, and mind the little green frog—he remembers the hidden upstream bend."* <br> **ID:** *"Jika kau temukan jurnal ini di tepi pinus, perahu tua itu milikmu. Fokuslah dengan tenang, biarkan kail mengalir, dan perhatikan kodok hijau itu—ia hafal jalan ke hulu."* |
| `letter_ch2_bamboo` | Chapter 1 Complete → Unlocks **Bamboo Mist Gorge** | **Echoes in the Mist** / *Gema di Balik Kabut* | **EN:** *"Well done! Between the bottle scraps I drew the northern gorge. When rain or mist settles on the jade falls, rare fins rise to listen. Ready a sturdier boat for the southern sea."* <br> **ID:** *"Bagus sekali! Di sobekan peta tergambar jurang bambu utara. Saat hujan atau kabut turun di air terjun giok, ikan langka akan muncul. Siapkan perahu lebih kuat untuk laut selatan."* |
| `letter_ch3_coral` | Chapter 2 Complete → Unlocks **Coral Cove** | **Beyond the Reef Cliff** / *Di Balik Tebing Karang* | **EN:** *"Your Cedar Skiff can now brave the southern cliffs! Beneath the turquoise cove live glowing reef creatures. Craft a charm and fit a bow lantern before crossing the Eastern Strait."* <br> **ID:** *"Perahu Cedarmu kini kuat menuju tebing selatan! Di bawah teluk biru hidup biota karang bercahaya. Rakit jimat dan pasang lentera perahu sebelum menyeberangi Selat Timur."* |
| `letter_ch4_maple` | Chapter 3 Complete → Unlocks **Maple Vale** | **Lanterns of Maple Vale** / *Lentera Lembah Maple* | **EN:** *"Across the Eastern Strait lies my favorite autumn village. Greet the stag and the red fox by the mirror lake. Stay awhile—under misty dusk, the Ember Lantern Koi still swims."* <br> **ID:** *"Di seberang Selat Timur ada desa gugur favoritku. Sapalah rusa dan rubah merah di tepi telaga cermin. Singgahlah—di senja berkabut, Koi Lentera Senja masih berenang."* |
| `letter_finale` | Chapter 4 Complete → **Base Game Ending** | **Keeper of Codock Island** / *Penjaga Pulau Codock* | **EN:** *"Every shore on my map now bears your footsteps and calm hours of work. The journal is yours to continue—the river never rushes, yet always arrives. Proud of you, always."* <br> **ID:** *"Setiap tepian di petaku kini menyimpan jejak dan jam fokusmu. Jurnal ini milikmu untuk dilanjutkan—sungai tak pernah terburu, namun selalu sampai. Kakek bangga padamu."* |

### 2.3 Non-Intrusive Delivery Rules
1. **Never Interrupt Active Focus:** Completing a Chapter objective during Focus marks the Chapter as **Ready to Claim** (`!`) with a gentle chime and a subtle amber dot on the `WORLD` tab—NO blocking modal pops up while the focus timer is ticking.
2. **Cozy Break Delivery:** When entering `Break` (after dismissing or alongside the Session Haul Card) OR when clicking `WORLD -> JOURNAL`, unread letters present a crisp parchment **Letter Card** (`[READ]` / `[CLAIM & SAIL]`).
3. **Permanent Archive:** All unlocked letters stay readable anytime in `WORLD -> JOURNAL` via compact letter tabs (`[1] [2] [3] [4] [★]`).
4. **Meeting Stealth Compliance:** All letter/quest toasts and audio chimes stay completely silent while `meeting_stealth_active == true`.

---

## 3. Guided Main Story Questline & Expanding Pacing Model

### 3.1 Economy & Pacing Calibration (Based on Live `game_config.json`)
From [data/game_config.json](data/game_config.json):
- **Standard Catch Rate:** `base_catch_interval_secs = 120s` → ~12 catches per 25m Pomodoro (`~15–22` catches with Rod Lv.2–4 + Weather + Bait).
- **Expected Coin Yield:** Average fish ~`24.2C` (`1.0×` parity across all 4 biomes) + `+20C` per Focus completion + `+5C` per task + Daily Orders (`~30–60C`) → **~300–450C per 25m Pomodoro**.
- **Typical User Cadence:** ~2–4 Pomodoro sessions/workday (`50–100 min/day`).

To create a rewarding **Stardew Valley–style expanding curve** (fast hook early → rich 1–2 week endgame in late biomes):

| Chapter | Active Biome | Target Real-World Pacing | Approximate Focus Time | Unlocks Upon Completion |
|---|---|---|---|---|
| **Chapter 1** | Cozy Riverbank | **1–2 workdays** *(fast early hook)* | ~1.5 – 2.5 hrs (`3–5` Pomodoros) | **Bamboo Mist Gorge** + `letter_ch2_bamboo` |
| **Chapter 2** | Bamboo Mist Gorge | **3–5 workdays** *(mid-game groove)* | ~4 – 6 hrs (`10–15` Pomodoros) | **Coral Cove** + `letter_ch3_coral` |
| **Chapter 3** | Coral Cove | **5–8 workdays** *(deep exploration)* | ~8 – 12 hrs (`18–28` Pomodoros) | **Maple Vale** + `letter_ch4_maple` |
| **Chapter 4** | Maple Vale *(Finale)* | **1–2 weeks** *(memorable cozy climax)* | ~14 – 22 hrs (`35–50` Pomodoros) | **Ending: Keeper of Codock Island**, `letter_finale`, Master Cosmetics & Title |

> **Total Base Main Story Duration:** ~3–4 weeks of natural daily work—long enough to feel like a genuine cozy RPG companion, short enough that dedicated players stay excited without burnout.

### 3.2 Exact Chapter Quest Definitions (Data-Driven)

Each Chapter has **4 clear, stress-free checklist objectives** that track automatically in the background (no manual "accept quest" friction) and naturally introduce Codock's core systems:

#### Chapter 1 — *Roots by the River* (*Akar di Tepi Sungai*) · `Cozy Riverbank`
| # | Objective ID | Requirement | Teaches / Highlights |
|---|---|---|---|
| 1 | `ch1_focus` | Complete **2 Focus Sessions** (or reach `50` total focus mins) | Core Pomodoro auto-fishing loop |
| 2 | `ch1_species` | Discover **5 unique Riverbank fish species** (out of 12) | Fishpedia & Time-of-Day variety |
| 3 | `ch1_rod` | Upgrade to **Wooden Rod Lv.2** (`100C`) | Selling fish & gear upgrades in `SHOP` |
| 4 | `ch1_bottle_or_frog` | Pet **Si Kodock** once **OR** catch a **Message Bottle** | Active cozy micro-interactions |
- **Chapter 1 Completion Reward:** Unlocks **Biome 2: Bamboo Mist Gorge**, `+50C`, `+3 Moss Crumb Bait`, unlocks `letter_ch2_bamboo`.

#### Chapter 2 — *Whispers in the Bamboo* (*Bisikan di Jurang Bambu*) · `Bamboo Mist Gorge`
| # | Objective ID | Requirement | Teaches / Highlights |
|---|---|---|---|
| 1 | `ch2_species` | Discover **5 unique Bamboo Gorge species** (out of 8) | Exploring Biome 2 native species |
| 2 | `ch2_orders` | Claim **3 Daily Fishing Orders** (cumulative) | Daily Orders loop & River Pearl drops |
| 3 | `ch2_craft` | Craft **2 items** at the **Tackle Bench** (`BAG -> CRAFT`) | Passive materials & crafting loop |
| 4 | `ch2_boat2` | Upgrade to **Cedar Skiff Lv.2** (`350C`) | Seaworthy hull needed to sail south |
- **Chapter 2 Completion Reward:** Unlocks **Biome 3: Coral Cove**, `+80C`, `+2 Glow Firefly Bait`, `+2 River Pearl`, unlocks `letter_ch3_coral`.

#### Chapter 3 — *Lanterns Over the Reef* (*Lentera di Atas Karang*) · `Coral Cove`
| # | Objective ID | Requirement | Teaches / Highlights |
|---|---|---|---|
| 1 | `ch3_species` | Discover **6 unique Coral Cove species** (out of 8) | Using Habitat Clues (Night/Evening/Bait) |
| 2 | `ch3_trophy` | Catch **5 Trophy Fish (`2★` or `3★`)** across any biome | Trophy grades, Moss Bait & Quick-Hook |
| 3 | `ch3_charm` | Unlock & own at least **1 Passive Charm** (*Frog Bell*, *Raindrop Charm*, or *Golden Lure*) | Deeper Tackle Bench crafting |
| 4 | `ch3_boat3` | Upgrade to **Lantern Sampan Lv.3** (`750C`) | Bow lantern required to cross the Eastern Strait |
- **Chapter 3 Completion Reward:** Unlocks **Biome 4: Maple Vale**, `+120C`, `+2 Star Bait`, `+1 Golden Scale`, unlocks `letter_ch4_maple`.

#### Chapter 4 — *Autumn Harvest Finale* (*Panen Musim Gugur — Akhir Cerita*) · `Maple Vale`
| # | Objective ID | Requirement | Teaches / Highlights |
|---|---|---|---|
| 1 | `ch4_wildlife` | Greet both the **Autumn Stag Deer** and **Red Fox** in Maple Vale | Wildlife micro-interactions & cozy immersion |
| 2 | `ch4_species` | Discover **7 unique Maple Vale species** (out of 8) | Deep species mastery using Fishpedia Clues |
| 3 | `ch4_mythic_or_rare` | Catch **1 Mythic Fish** (any biome) **OR** **8 Rare/Mythic catches** total | Satisfying big-catch excitement without punishing bad RNG! |
| 4 | `ch4_focus_mastery` | Reach **600 total Focus Minutes** (10 hours cumulative) **AND** complete at least **2 Cozy Bundles** | Ties real-world productivity + Stardew Bundle donation into a true finale |
- **Chapter 4 Completion Reward (Base Game Ending):**
  - Unlocks `letter_finale` (*Keeper of Codock Island*)
  - Grants permanent Angler Title: **`KEEPER OF CODOCK`** / **`PENJAGA CODOCK`** (displayed on Angler Card / Journal)
  - Unlocks exclusive **stat-free** Finale Cosmetic: **Master Angler Crown / Golden Lantern Hat** (or **Grandpa's Heritage Haori** + **Golden Trophy Decor** for dock/cliff!)
  - `+200C` + `+3 Star Bait` + celebratory golden sparkle burst.

### 3.3 Biome Access Transition & QA Escape Hatch
- **New Saves:** `CozyRiverbank` starts `Unlocked` (`BiomeAccess::Starter`). `BambooMistGorge`, `CoralCove`, and `MapleVale` use `BiomeAccess::StoryChapter { chapter_required: 2 | 3 | 4 }` (locked behind gentle misty clouds on the World Map until the preceding Chapter is claimed).
- **World Map Locked Preview:** Clicking a locked base biome pin on `WORLD -> SPOTS` still opens its Spot Detail Drawer showing its scenic postcard vibe, silhouetted native species count (`?/8`), and exact unlock banner (e.g., `"Complete Chapter 1 in JOURNAL to sail here!"`) with a 1-click `[OPEN JOURNAL]` shortcut button!
- **Dev / Demo Flag:** Add CLI flag `--unlock-all` (and keep `--fast-demo` compatible) so developers, reviewers, and preview dumps can jump directly to any biome at will.

---

## 4. Cozy Bundles — Manual Donation System (Stardew Community Center Style)

### 4.1 Core Mechanics (Manual Player Agency)
Per design alignment, **players manually manage their own Bag**—creating a genuinely fun decision loop every time they check their haul:
1. **Manual Donation Only:** Opening `WORLD -> BUNDLES` displays each Bundle's 4 required slots. Clicking a slot where the player currently holds a matching item in `save.basket` (for fish) or `save.materials` (for materials) activates a crisp **`[DONATE]`** button.
2. **Item Consumption:** Confirming `[DONATE]` consumes `1` matching fish from `save.basket` (preferring lowest unlocked star grade first if multiple copies exist, e.g. donates `1★` before `3★`!) or `N` units from `save.materials`, plays a warm chime, and permanently stamps that Bundle slot as **Completed**!
3. **No Forced Auto-Lock (Player Decides!):**
   - `SELL ALL` continues to respect only the player's own manual **`[LOCK]`** state.
   - To make manual management feel delightful (just like Stardew Valley's pulsing Community Center icon!), when viewing a fish in **`BAG -> FISH`**, if that species is still needed by an incomplete unlocked Bundle, the Bag Inspector displays a tiny cozy leaf tag: **`BND`** / **`Needed by Bundle`** (in `SAGE_LEAF`). The player then chooses: *"Lock it now, donate it in `WORLD -> BUNDLES`, or sell it for coins!"*
4. **Locked-Fish Protection:** If the only copy of a fish in the Bag is `[LOCK]`-ed, `[DONATE]` shows a friendly hint (`"Unlock fish in BAG to donate"`) so cherished trophies are never accidentally sacrificed.
5. **Bundle Availability:** Each biome's Bundle unlocks as soon as that biome is unlocked (so Chapter 1 immediately introduces the *Riverbank Bundle*, and players can work on Bundles in parallel with the Main Story!).

### 4.2 The 4 Base-Game Cozy Bundles

Every Bundle has **4 balanced slots** (mix of common/uncommon/rare native fish + 1 material or trophy twist) and grants **100% stat-free cosmetic + cozy supply rewards**:

| Bundle | Biome | Slot 1 | Slot 2 | Slot 3 | Slot 4 | Completion Reward (0% P2W) |
|---|---|---|---|---|---|---|
| **1. Riverbank Heritage** (*Warisan Sungai*) | Cozy Riverbank | `River Carp` (any ★) | `Morning Trout` (Morning) | `Lantern Eel` (Night) | `3× River Moss` | **Cosmetic:** *Lotus Crown* (or new *River Lily Bobber*) + `+60C` + `+2 Firefly Bait` |
| **2. Misty Gorge Zen** (*Zen Jurang Bambu*) | Bamboo Mist Gorge | `Jade Goby` (any ★) | `Emerald Perch` (Morning) | `Gorge River Crab` (Evening/Rain) | `2× Glow Pebble` | **Cosmetic:** *Bamboo Kasa* (or new *Zen Teapot Dock Decor*) + `+80C` + `+2 Star Bait` |
| **3. Coral Reef Treasury** (*Khazanah Karang*) | Coral Cove | `Coral Clownfish` (any ★) | `Luminous Squid` (Evening) | `Coral Seahorse` (Night/Rare) | `2× River Pearl` | **Cosmetic:** *Coral Shell Bobber* (or *Coastal Sailor Scarf*) + `+100C` + `+2 Star Bait` |
| **4. Autumn Harvest Hearth** (*Hangat Musim Gugur*) | Maple Vale | `Amber Bitterling` (any ★) | `Crimson Crayfish` (Evening/Rain) | `Harvest Salmon` (Rare) | `1× Golden Scale` | **Cosmetic:** *Autumn Maple Wreath Hat* (or *Cozy Campfire Lantern Decor*) + `+150C` + `+3 Star Bait` |

- **Grand 4-Bundle Perfection Reward (*Master Curator of Codock*):** Completing all 4 Base Bundles unlocks an exclusive **Grand Master Cosmetic Set** (e.g., *Grandpa's Golden Straw Hat* / *Heritage Coat* + permanent golden wreath icon beside the Angler's name in Journal) — purely cosmetic, huge pride!
- *Note on Existing Cosmetics:* Where a cosmetic already exists in `crafting.rs` / `wardrobe.rs`, Bundle rewards will grant **brand-new exclusive Bundle-only cosmetics** (4 new sprites/palettes in `Cozy Riverbank 24`, or if already owned via future changes, gracefully convert to bonus coins + Star Bait).

---

## 5. Fishing Depth & Fishpedia Habitat Clues

### 5.1 Zero-Duplication Habitat Clue System
Instead of hardcoding separate hint strings that could drift out of sync with gameplay math, **Habitat Clues are derived directly from `ItemDef.time_bonus` (`data/game_config.json`) + `FishingMachine` weather/bait rules (`src/core/fishing.rs`)**:

- **Undiscovered Fish Card in `WORLD -> FISHPEDIA`:**
  - Displays dark `INK_PLUM` silhouette (`???`) + Rarity color dot (`Common` / `Uncommon` / `Rare` / `Mythic`) + **2 concise Clue Lines**:
    - **Line 1 (Time & Weather Clue):**
      - `morning_10` / `morning_20` → `Morning` / *Pagi*
      - `day_15` → `Daytime` / *Siang*
      - `evening_25` → `Evening` / *Sore*
      - `night_15` / `night_25` → `Night` / *Malam*
      - Bottom-dweller rain-boosted species (`catfish`, `loach`, `eel`, `crab`, `crayfish`, `goby`) → appends `+ Rain` / *+ Hujan*
      - Mist-boosted rare/mythic species → appends `+ Misty` / *+ Kabut*
    - **Line 2 (Bait / Luck Clue):**
      - `luck_boosted` → `Try Firefly/Luck` / *Coba Kunang/Luck*
      - `luck_strong` → `High Luck + Star Bait` / *Luck Tinggi + Bintang*
      - `none` → `Any time & weather` / *Kapan saja*
- **Discovered Fish Card:** Continues showing full sprite, name, caught count, personal best weight (`g`), highest Trophy stars (`1★–3★`), AND a tiny compact habitat tag so players know how to re-catch it for Daily Orders or Cozy Bundles!

### 5.2 Complete 36-Species Habitat Reference Matrix (Base Game)

| Biome | Common (Any / Time) | Uncommon (Time / Weather) | Rare (Time / Mist / Luck) | Mythic (Peak Luck / Star Bait) |
|---|---|---|---|---|
| **Cozy Riverbank (12)** | River Carp *(Any)*, River Loach *(Any + Rain)*, Whiskered Catfish *(Night + Rain)*, Sunlit Bluegill *(Day)*, Moss Snakehead *(Morning)* | Morning Trout *(Morning)*, Lantern Eel *(Night + Rain)*, Crimson Koi *(Luck)* | Silver Arowana *(Evening + Mist)*, Jade River Turtle *(Luck)*, Golden Carp *(High Luck + Mist)* | **River Spirit Koi** *(High Luck + Star Bait + Mist)* |
| **Bamboo Mist Gorge (8)** | Bamboo Minnow *(Day)*, Jade Goby *(Morning + Rain)*, Mist Loach *(Any + Rain)* | Emerald Perch *(Morning)*, Gorge River Crab *(Evening + Rain)* | Banded Bamboo Eel *(Night + Rain)*, Cloud Fin Koi *(Luck + Mist)* | **Mist Dragon Fish** *(High Luck + Star Bait + Mist)* |
| **Coral Cove (8)** | Coral Clownfish *(Day)*, Reef Blue Tang *(Morning)*, Red Reef Crab *(Any + Rain)* | Sun Butterflyfish *(Morning)*, Luminous Squid *(Evening)* | Coral Seahorse *(Night + Mist)*, Reef Lionfish *(Luck + Mist)* | **Pearl Manta Ray** *(High Luck + Star Bait + Mist)* |
| **Maple Vale (8)** | Maple Minnow *(Day)*, Copper Loach *(Any + Rain)*, Amber Bitterling *(Morning)* | Crimson Crayfish *(Evening + Rain)*, Crimson Perch *(Morning)* | Golden Medaka *(Night + Mist)*, Harvest Salmon *(Luck + Mist)* | **Ember Lantern Koi** *(High Luck + Star Bait + Mist)* |

### 5.3 Post-Game "Forever Desk Companion" Loop
After finishing Chapter 4 (*Keeper of Codock Island*), players always have cozy long-term goals without grind pressure:
1. **100% Base Fishpedia Perfection (`36/36`)** & **Gold Star Mastery** (catching `3★` Trophy weight for favorite species).
2. **All 4 Cozy Bundles** (Grand Curator reward).
3. **Full Modular Wardrobe & Tackle Bench Collection** (44+ outfit items, hats, bobbers, dock decor).
4. **Daily Fishing Orders & Weekly/Monthly Focus Streaks** (Focus Streak + Almanac Monthly Heatmap).
5. **Future Free Updates & Expedition Postcard DLCs**.

---

## 6. Future Expansion & Paid Steam DLC Architecture (*"Expedition Postcard DLC"*)

### 6.1 Product Philosophy (Zero Paywall, High Goodwill on Steam)
Codock launches as a **~Rp 40.000 Buy-to-Play Base Game on Steam** containing all 4 Base Biomes + the complete 4-Chapter Main Story + 4 Cozy Bundles. Future paid maps follow the **"Expedition Postcard DLC"** model:

| Principle | Exact Rule |
|---|---|
| **1. Base Game Is 100% Complete** | Main Story (Ch.1–4), all mechanical gear (Rods Lv.1–5, Boats Lv.1–3, Baskets Lv.1–3, all Charms), and `Base 100%` Fishpedia/Steam Achievements NEVER require any DLC. |
| **2. Strict `1.0×` Anti-P2W Parity** | Every DLC biome MUST pass the automated `< 4%` coin-curve parity test against `Cozy Riverbank` and drop the same universal crafting materials. Buying a DLC never speeds up farming. |
| **3. Self-Contained Side-Story Pack** | Each Expedition Postcard DLC (e.g., *Snowy Hot Spring*, *Moonlit Sakura Shrine*, *Starlight Glacier*) ships as a complete artistic experience: **1–2 new tall/custom dioramas**, **1 independent mini-story (3–4 postcard steps + farewell note)**, **1 local Cozy Bundle**, **8 native species**, **2–3 themed stat-free cosmetics**, **exclusive procedural soundscape**, and **4-edge Smart Notch theme**. |
| **4. Clean Base vs. DLC Separation** | `WORLD -> FISHPEDIA`, `WORLD -> JOURNAL`, and `WORLD -> BUNDLES` track Base Progress (`Base: 36/36 · 100%`) independently from owned Expeditions (`DLC: 8/8`). Unowned DLC species NEVER appear as missing silhouettes in Base Fishpedia! |
| **5. Respectful World Map Presence** | Unowned DLC horizons appear organically on the outer archipelago map (e.g., misty far-northeast peaks `???` labeled `"Expedition Postcard"`). Clicking shows a calm scenic preview card & Steam Store link—NEVER unsolicited pop-ups or nag banners. |

### 6.2 Technical Extensibility Contract (Adding Biome 5+ Free OR Paid)
To add either a **new Free Base Biome** (e.g. a future free anniversary update!) OR a **Paid Steam DLC Biome** later, the data model supports multiple independent Story Arcs cleanly:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StoryArcId {
    /// Core 4-chapter base-game story (`is_base_game = true`)
    MainJourney,
    /// Self-contained Expedition Postcard side-story for an expansion/DLC biome
    Expedition(BiomeId),
}
```
- **Biome Unlock Policy (`BiomeAccess` in `src/core/biome.rs`):**
  - `BiomeAccess::Starter` → `CozyRiverbank`
  - `BiomeAccess::StoryChapter { chapter: u8 }` → `BambooMistGorge (2)`, `CoralCove (3)`, `MapleVale (4)` (and any future free base biome!)
  - `BiomeAccess::FreeOpen` → Dev/promo free open spots
  - `BiomeAccess::Unlockable { .. }` → Optional non-story coin/boat unlocks
  - `BiomeAccess::DlcEntitlement { steam_app_id: u32 }` → Paid Steam DLC biomes (immediately unlocked upon owning the Steam App ID, starting their own optional `StoryArcId::Expedition(biome)` mini-quest right away!)
- **Dynamic World Map Horizon Scaling:** `world_map.rs` already separates Codock Main Island (`RIVER`, `BAMBOO`, `CORAL`), Eastern Isle (`MAPLE`), and the cloud-veiled Far-Northeast Frontier (`???`). Future Expedition DLCs can either reveal outer archipelago pins OR add a clean `[MAIN MAP] / [EXPEDITIONS]` map-page switcher once >6 biomes exist!

---

## 7. UI/UX Pixel Layout & Navigation Blueprint (`360×240`)

Codock preserves its **flat 2-level 5-Pillar Top Navigation**: `FOCUS | WORLD | BAG | SHOP | SETUP`.

### 7.1 Upgraded `WORLD` Pillar (`SPOTS | JOURNAL | BUNDLES | FISHPEDIA`)
Inside the `360×150` top wooden panel (body area `x=8..352, y=28..143`):

- **Sub-Tab Bar (`y=28..40`, height `12px`, total width `340px` at `x=10..350`):**
  - `[SPOTS]` (`x=10, w=58`) — Interactive Global Archipelago World Map
  - `[JOURNAL]` (`x=70, w=68`) — Main Story Chapters & Grandpa's Letters *(amber dot if unread letter or claimable chapter!)*
  - `[BUNDLES]` (`x=140, w=68`) — 4 Cozy Donation Bundles *(amber dot if Bag has a donatable item!)*
  - `[FISHPEDIA]` (`x=210, w=72`) — Full-width `2×3` Species Log with Habitat Clues
  - Right Progress Pill (`x=286..350`): `Ch.2` or `36/36` compact status indicator!

### 7.2 `WORLD -> JOURNAL` Layout (`y=43..141`, height `98px`)
```text
+-----------------------------------------------------------------------+
| [1:RIVER v] [2:BAMBOO *] [3:CORAL ?] [4:MAPLE ?]    [LETTERS (2)]     |  y=43..55
+----------------------------------+------------------------------------+
| CHAPTER 2: WHISPERS IN BAMBOO    |  GRANDPA'S NOTE                    |
|                                  |  "Between the bottle scraps I      |
| [v] 5/5 Bamboo Gorge species     |   drew the northern gorge. When    |
| [v] 3/3 Daily Orders claimed     |   rain or mist settles on the      |
| [ ] 1/2 Tackle Bench crafts      |   jade falls, rare fins rise..."   |
| [ ] Boat Lv.2 (Cedar Skiff)      |                                    |
|                                  |  Reward: Unlock Coral Cove +80C    |
| [====>.......] 50%               |          [ CLAIM CHAPTER! ]        |
+----------------------------------+------------------------------------+
```
- **Left Column (`x=10..182, w=172`):** Active chapter title, 4 crisp checklist rows (`[v]` in `SAGE_LEAF` / `[ ]` in `PARCHMENT_MID` with live `cur/target` counters), and horizontal pixel progress bar.
- **Right Column (`x=186..350, w=164`):** Warm parchment Grandpa's Letter excerpt (clickable `[READ FULL]` / `[LETTERS]` to browse all unlocked letters) + reward preview + **`[CLAIM & UNLOCK!]`** button (lights up `AMBER_GOLD` when all 4 objectives are complete!).

### 7.3 `WORLD -> BUNDLES` Layout (`y=43..141`, height `98px`)
```text
+-----------------------------------------------------------------------+
| [RIVER 4/4] [BAMBOO 2/4*] [CORAL 0/4] [MAPLE LOCK]   Base: 6/16       |  y=43..55
+-------------------------------------+---------------------------------+
|  [Sprite]  [Sprite]  [Sprite] [Mat] |  EMERALD PERCH                  |
|  Jade Goby Emerald   Gorge    2x    |  Status: In your Bag! (1★)      |
|  [DONE]    [READY!]  Crab     Glow  |  Hint: Bamboo • Morning         |
|                                     |                                 |
|  Bundle Reward: Zen Teapot Decor    |  [ DONATE FROM BAG ]            |
|                 +80C +2 Star Bait   |  (Consumes 1 fish from Bag)     |
+-------------------------------------+---------------------------------+
```
- **Left Panel (`x=10..216, w=206`):** 4 chunky visual item slots (`46×48` each) showing actual `16×16` sprites (silhouette if undiscovered, colored sprite with green checkmark if donated, warm amber glow border if currently in player's Bag!), plus Bundle completion reward footer.
- **Right Inspector (`x=220..350, w=130`):** Selected slot's 2× sprite preview, name, Habitat Clue (so you know how to catch it right from the Bundle screen!), live availability count (`In Bag: 2` / `Locked in Bag` / `Not in Bag`), and manual **`[DONATE]`** button!

### 7.4 `BAG -> FISH` Subtle Bundle Hint
- When inspecting a fish in `BAG -> FISH` whose `item_id` matches an incomplete slot of an unlocked Bundle, display a crisp `SAGE_LEAF` pill beside its name: **`BND`** (and localized tooltip/subtitle `"Wanted by Bundle"` / `"Dicari Bundle"`).
- Player retains **100% manual control** over `[LOCK]`, `SELL 1`, `SELL ALL`, or going to `WORLD -> BUNDLES` to `[DONATE]`.

### 7.5 Notification Dots & Break-Time Letter Card
- **Top Nav `WORLD` Tab:** Shows a `4×4` `AMBER_GOLD` notification dot whenever:
  1. A Grandpa Letter is unread, **OR**
  2. Current Story Chapter is ready to claim, **OR**
  3. At least 1 incomplete Bundle slot can be donated from the player's current Bag.
- **Peek / Expanded Break Cue:** When a Chapter finishes during Focus, as soon as the session transitions to `Break` (and Meeting Stealth is off), a gentle banner line on the Break Haul Card notes `"New note from Grandpa! Open WORLD -> JOURNAL"` (zero modal collision with the Haul Card!).

---

## 8. Rust Technical Architecture, Persistence & Smart Retroactive Migration

### 8.1 New & Updated Modules
| Module | Responsibility |
|---|---|
| `src/core/journal.rs` *(new)* | Static catalog of `STORY_CHAPTERS` (4 Base Chapters + future `StoryArcId::Expedition` hooks), `STORY_LETTERS` (bilingual EN/ID), `COZY_BUNDLES` (4 Base Bundles), objective evaluation helpers, Fishpedia Habitat Clue generator, and Smart Retroactive Migration logic |
| `src/core/biome.rs` | Add `BiomeAccess::StoryChapter { chapter: u8 }`, switch Biomes 2–4 from `FreeOpen` to `StoryChapter { 2/3/4 }` (with `--unlock-all` override support) |
| `src/core/state.rs` | Extend `SaveData` with `#[serde(default)]` journal/bundle/counter fields; track cumulative stats (`orders_claimed`, `items_crafted`, `trophies_caught`, `rare_or_mythic_caught`, `petted_maple_deer`, `petted_maple_fox`); expose `claim_story_chapter()`, `donate_bundle_slot()`, `read_story_letter()`, `is_item_needed_by_bundle()` |
| `src/core/crafting.rs` / `wardrobe.rs` | Register the 4–5 new **exclusive stat-free Bundle & Finale cosmetics** (strict `Cozy Riverbank 24`, verified via `scripts/verify_assets.py`) |
| `src/renderer/ui.rs` | Upgrade `WORLD` sub-tabs to `SPOTS | JOURNAL | BUNDLES | FISHPEDIA`; render Journal, Letter modal, Bundles manual-donation view, Fishpedia Habitat Clues, `BND` tag in `BAG -> FISH`, and `WORLD` amber notification dot |
| `src/renderer/world_map.rs` | Render locked-biome veil/lock pin & `"Complete Ch.X in JOURNAL"` drawer button (`[OPEN JOURNAL]`) |
| `src/sync/drive_save.rs` | Ensure cloud save merge performs **monotonic union** on `claimed_chapters`, `read_letters`, `donated_bundle_slots`, `claimed_bundles`, and `unlocked_biomes` so multi-PC sync never loses story or bundle progress |

### 8.2 Backward-Compatible `SaveData` Schema (`#[serde(default)]`)

```rust
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct JournalSaveData {
    /// Claimed chapter IDs, e.g. ["ch1_riverbank", "ch2_bamboo"]
    #[serde(default)]
    pub claimed_chapters: Vec<String>,
    /// Read letter IDs, e.g. ["letter_ch1_intro"]
    #[serde(default)]
    pub read_letters: Vec<String>,
    /// Donated bundle slot keys, e.g. ["bnd_river:0", "bnd_river:1"]
    #[serde(default)]
    pub donated_bundle_slots: Vec<String>,
    /// Completed & claimed bundle IDs, e.g. ["bnd_river"]
    #[serde(default)]
    pub claimed_bundles: Vec<String>,
    /// Whether the Grand 4-Bundle Perfection reward was claimed
    #[serde(default)]
    pub grand_bundle_claimed: bool,
    /// Cumulative lifetime milestones tracked cleanly for Chapter objectives
    #[serde(default)]
    pub orders_claimed_total: u32,
    #[serde(default)]
    pub items_crafted_total: u32,
    #[serde(default)]
    pub trophy_catches_total: u32,
    #[serde(default)]
    pub rare_or_mythic_catches_total: u32,
    #[serde(default)]
    pub petted_maple_deer: bool,
    #[serde(default)]
    pub petted_maple_fox: bool,
    /// Guard flag so Smart Retroactive Migration runs once cleanly on pre-Feature-21 saves
    #[serde(default)]
    pub migrated_v1: bool,
}
```
- Added directly to `SaveData` as:
  ```rust
  #[serde(default)]
  pub journal: JournalSaveData,
  ```
- **Zero Breaking Changes:** Any legacy `save.json` loads with `JournalSaveData::default()` and triggers Smart Retroactive Migration automatically on startup.

### 8.3 Smart Retroactive Migration Algorithm (For Existing Saves)
When `GameState::new` loads a save where `!save.journal.migrated_v1`:
1. **Preserve Visited & Active Biomes:**
   - Ensure `save.active_biome` and any biome where the player already has `>= 1` discovered native fish in `save.collection` remain in `save.unlocked_biomes` (a player already chilling in Maple Vale is NEVER booted out or re-locked!).
2. **Backfill Lifetime Counters from Existing Save Evidence:**
   - `trophy_catches_total` ← at least count of species in `save.collection` with `best_grade >= 2` + locked/bagged `2★+` fish.
   - `rare_or_mythic_catches_total` ← sum of `caught_count` for all `Rare`/`Mythic` items in `save.collection`.
   - `items_crafted_total` ← count of non-starter craft-only gear/charms already present in `save.unlocked_gear`.
   - `orders_claimed_total` ← count of already `claimed` orders in `save.daily_orders`.
3. **Keep Letters & Rewards Enjoyable:**
   - Do **NOT** silently skip `claimed_chapters` or mark Grandpa's Letters as already read! Instead, chapters whose objectives are already met show up as **Ready to Claim (`!`)** in `WORLD -> JOURNAL`, so returning players can read every Grandpa Letter and claim every Chapter reward at their own pace!
4. **Mark Complete:** Set `save.journal.migrated_v1 = true` and `dirty_save = true`.

---

## 9. Phased Implementation Roadmap & Automated Test Plan

### Phase A — Core Journal Data, Habitat Clues & Smart Migration
- Create `src/core/journal.rs` (4 Chapters, 5 Bilingual Letters, 4 Cozy Bundles, Habitat Clue helper, Smart Retroactive Migration).
- Add `JournalSaveData` (`#[serde(default)]`) to `SaveData` + lifetime stat hooks in `src/core/state.rs`.
- Render **Habitat Clues** on undiscovered & discovered cards in `WORLD -> FISHPEDIA`.

### Phase B — Guided Main Story UI, Grandpa's Letters & World Map Gating
- Switch Biomes 2–4 to `BiomeAccess::StoryChapter { 2/3/4 }` in `src/core/biome.rs` + add `--unlock-all` CLI flag in `src/main.rs`.
- Upgrade `WORLD` sub-tabs to `SPOTS | JOURNAL | BUNDLES | FISHPEDIA`.
- Implement `WORLD -> JOURNAL` checklist UI, full parchment Letter Reader modal, Break-time letter hint, and World Map locked-biome drawer (`[OPEN JOURNAL]`).

### Phase C — Manual-Donation Cozy Bundles, Exclusive Cosmetics & Bag Hint
- Add 5 new `Cozy Riverbank 24` pixel-art sprites for the 4 Bundle exclusive cosmetics + 1 Base Finale reward in `scripts/art_crafting.py` (run `generate_assets.py` → `verify_assets.py`, `0 ERRORS`).
- Implement `WORLD -> BUNDLES` visual 4-slot UI + manual `[DONATE]` (lowest-grade-first, lock-safe) + subtle `BND` indicator in `BAG -> FISH`.
- Update `src/sync/drive_save.rs` cloud merge to monotonically union `JournalSaveData`.

### Phase D — QA, Visual Previews & Documentation
- Add preview dumps in `src/main.rs`: `rust_world_journal_2x.png`, `rust_world_letter_2x.png`, `rust_world_bundles_2x.png`, `rust_fishpedia_clues_2x.png`, and `rust_world_map_locked_2x.png`.
- Visually inspect all rendered PNGs + verify strict hard binary alpha (`0`/`255`), `0` compiler warnings, and RAM footprint `< 20 MB`.
- Document in `docs/features/21_anglers_journal_quests_and_bundles.md`, `docs/features/README.md`, and `PROJECT_CONTEXT.md`.

### Planned Automated Unit Tests (`src/main.rs`)
1. `test_journal_chapter_progression_and_guided_biome_unlocks` — verifies Ch.1–Ch.4 objective evaluation, sequential biome unlocking (`River -> Bamboo -> Coral -> Maple`), Base Ending unlock, and `--unlock-all` override.
2. `test_journal_retroactive_migration_preserves_legacy_saves` — verifies pre-Feature-21 saves retain all visited/discovered biomes without losing items, backfill counters accurately, and expose ready-to-claim Chapters & Letters.
3. `test_cozy_bundles_manual_donation_lock_safety_and_rewards` — verifies manual `[DONATE]` consumes lowest-grade unlocked fish first, refuses locked trophies until unlocked, grants exclusive stat-free rewards, and shows `BND` hint in Bag.
4. `test_fishpedia_habitat_clues_and_dlc_base_completion_isolation` — verifies Habitat Clues match `game_config.json` + weather/bait rules, Base `36/36` completion stays isolated from `DlcEntitlement` biomes, and all new Journal/Bundle/Letter screens preserve strict hard binary alpha (`0`/`255`).
