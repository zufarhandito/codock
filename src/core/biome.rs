//! Data-driven Multi-Biome catalog, access policies & Anti-P2W economy parity definitions.
//!
//! Design principles:
//! 1. **Normalized Economy Parity (`1.0x`)**: Every biome — whether Starter, Free/Unlockable,
//!    or future Steam DLC Scenery — shares an identical expected coin-rate curve and universal
//!    crafting material drop rates (zero Pay-to-Win).
//! 2. **Pluggable Access Policy (`BiomeAccess`)**: Switching a biome between `Starter`,
//!    `FreeOpen`, `Unlockable` (boat/species/coin progression), or `DlcEntitlement` (Steam App ID)
//!    is a 1-line change in `BIOMES` with zero rewiring in UI, economy, or persistence.
//! 3. **Base-Game Completion Fairness (`is_base_game`)**: Optional DLC biomes track their own
//!    species logbook independently so non-DLC players can always reach 100% base completion.

use crate::core::i18n::Locale;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BiomeId {
    CozyRiverbank,
    BambooMistGorge,
    CoralCove,
    MapleVale,
    FrostpineValley,
}

impl BiomeId {
    #[allow(dead_code)]
    pub const ALL: [BiomeId; 5] = [
        BiomeId::CozyRiverbank,
        BiomeId::BambooMistGorge,
        BiomeId::CoralCove,
        BiomeId::MapleVale,
        BiomeId::FrostpineValley,
    ];

    pub fn id(self) -> &'static str {
        match self {
            BiomeId::CozyRiverbank => "cozy_riverbank",
            BiomeId::BambooMistGorge => "bamboo_mist_gorge",
            BiomeId::CoralCove => "coral_cove",
            BiomeId::MapleVale => "maple_vale",
            BiomeId::FrostpineValley => "frostpine_valley",
        }
    }

    pub fn from_id(s: &str) -> Self {
        match s {
            "bamboo_mist_gorge" => BiomeId::BambooMistGorge,
            "coral_cove" => BiomeId::CoralCove,
            "maple_vale" => BiomeId::MapleVale,
            "frostpine_valley" => BiomeId::FrostpineValley,
            _ => BiomeId::CozyRiverbank,
        }
    }

    pub fn def(self) -> &'static BiomeDef {
        biome_def(self)
    }

    /// Per-biome logical Peek diorama dimensions `(width, height)`.
    /// Maple Vale & Frostpine Valley use a tall scenic `180x135` valley silhouette; Biomes 1-3 stay `180x90`.
    pub fn peek_dimensions(self) -> (u32, u32) {
        match self {
            BiomeId::MapleVale | BiomeId::FrostpineValley => (180, 135),
            _ => (180, 90),
        }
    }
}

/// Pluggable unlock/monetization model for each biome.
/// Changing how a biome is unlocked only requires updating its `BiomeDef.access` field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum BiomeAccess {
    /// Always unlocked from day 1 (starter location).
    Starter,
    /// Open freely without unlock gate (ideal for evaluation / base-game open travel).
    FreeOpen,
    /// Unlocked automatically upon completing the preceding Main Story Chapter (`chapter = 2..4`).
    StoryChapter { chapter: u8 },
    /// Unlocked via in-game progression (boat level, discovered species, and/or coins).
    Unlockable {
        min_boat_level: u8,
        min_unique_fish: usize,
        coin_cost: u32,
    },
    /// Future Steam DLC cosmetic scenery pack (0% P2W — Normalized Economy Parity 1.0x).
    DlcEntitlement { steam_app_id: u32 },
}

#[derive(Debug, Clone, Copy)]
pub struct BiomeDef {
    pub id: BiomeId,
    pub access: BiomeAccess,
    /// Whether this biome counts toward base-game 100% completion (false for optional DLC).
    #[allow(dead_code)]
    pub is_base_game: bool,
    /// Strict economy parity multiplier (always 1.0 so paid/extra biomes never create P2W).
    #[allow(dead_code)]
    pub economy_parity_mult: f64,
    /// Ambient low-lying gorge mist even during clear weather.
    pub ambient_mist: bool,
    pub name_en: &'static str,
    pub name_id: &'static str,
    pub short_en: &'static str,
    pub short_id: &'static str,
    pub vibe_en: &'static str,
    pub vibe_id: &'static str,
    pub desc_en: &'static str,
    pub desc_id: &'static str,
    #[allow(dead_code)]
    pub emblem_sprite: &'static str,
    pub mountains_sprite: &'static str,
    pub bg_sprite: &'static str,
    pub dock_sprite: &'static str,
}

impl BiomeDef {
    pub fn name(&self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => self.name_en,
            Locale::Id => self.name_id,
        }
    }

    pub fn short_name(&self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => self.short_en,
            Locale::Id => self.short_id,
        }
    }

    pub fn vibe_tag(&self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => self.vibe_en,
            Locale::Id => self.vibe_id,
        }
    }

    pub fn desc(&self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => self.desc_en,
            Locale::Id => self.desc_id,
        }
    }

    /// Check whether this biome is currently accessible to the player.
    pub fn is_unlocked(&self, unlocked_ids: &[String], owned_dlc_app_ids: &[u32]) -> bool {
        match self.access {
            BiomeAccess::Starter | BiomeAccess::FreeOpen => true,
            BiomeAccess::StoryChapter { .. } | BiomeAccess::Unlockable { .. } => {
                unlocked_ids.iter().any(|id| id == self.id.id())
            }
            BiomeAccess::DlcEntitlement { steam_app_id } => {
                owned_dlc_app_ids.contains(&steam_app_id)
            }
        }
    }

    /// Check whether a currently-locked `Unlockable` biome meets its progression requirements.
    pub fn can_unlock(&self, boat_level: u8, unique_fish_discovered: usize, coins: u32) -> bool {
        match self.access {
            BiomeAccess::Unlockable {
                min_boat_level,
                min_unique_fish,
                coin_cost,
            } => {
                boat_level >= min_boat_level
                    && unique_fish_discovered >= min_unique_fish
                    && coins >= coin_cost
            }
            _ => false,
        }
    }

    /// Coin cost required if this biome uses `BiomeAccess::Unlockable`.
    pub fn unlock_coin_cost(&self) -> u32 {
        match self.access {
            BiomeAccess::Unlockable { coin_cost, .. } => coin_cost,
            _ => 0,
        }
    }

    /// Human-readable status badge for the `WORLD` map inspector.
    pub fn access_badge(&self, locale: Locale) -> &'static str {
        match (self.access, locale) {
            (BiomeAccess::Starter, Locale::En) => "STARTER",
            (BiomeAccess::Starter, Locale::Id) => "AWAL",
            (BiomeAccess::FreeOpen, Locale::En) => "OPEN",
            (BiomeAccess::FreeOpen, Locale::Id) => "BUKA",
            (BiomeAccess::StoryChapter { chapter: 2 }, Locale::En) => "CH.1",
            (BiomeAccess::StoryChapter { chapter: 2 }, Locale::Id) => "BAB 1",
            (BiomeAccess::StoryChapter { chapter: 3 }, Locale::En) => "CH.2",
            (BiomeAccess::StoryChapter { chapter: 3 }, Locale::Id) => "BAB 2",
            (BiomeAccess::StoryChapter { chapter: 4 }, Locale::En) => "CH.3",
            (BiomeAccess::StoryChapter { chapter: 4 }, Locale::Id) => "BAB 3",
            (BiomeAccess::StoryChapter { chapter: 5 }, Locale::En) => "CH.4",
            (BiomeAccess::StoryChapter { chapter: 5 }, Locale::Id) => "BAB 4",
            (BiomeAccess::StoryChapter { .. }, Locale::En) => "STORY",
            (BiomeAccess::StoryChapter { .. }, Locale::Id) => "CERITA",
            (BiomeAccess::Unlockable { .. }, Locale::En) => "UNLOCK",
            (BiomeAccess::Unlockable { .. }, Locale::Id) => "BUKA",
            (BiomeAccess::DlcEntitlement { .. }, Locale::En) => "DLC",
            (BiomeAccess::DlcEntitlement { .. }, Locale::Id) => "DLC",
        }
    }
}

pub const BIOMES: [BiomeDef; 5] = [
    BiomeDef {
        id: BiomeId::CozyRiverbank,
        access: BiomeAccess::Starter,
        is_base_game: true,
        economy_parity_mult: 1.0,
        ambient_mist: false,
        name_en: "Cozy Riverbank",
        name_id: "Tepi Sungai Cozy",
        short_en: "RIVER",
        short_id: "SUNGAI",
        vibe_en: "PINE VALLEY",
        vibe_id: "LEMBAH PINUS",
        desc_en: "Lush pines, warm cedar pier & cozy river frogs.",
        desc_id: "Pinus rimbun, dermaga kayu & kodok sungai.",
        emblem_sprite: "scenery_mini_pine",
        mountains_sprite: "scenery_river_mountains",
        bg_sprite: "scenery_river_bg",
        dock_sprite: "scenery_river_dock",
    },
    BiomeDef {
        id: BiomeId::BambooMistGorge,
        access: BiomeAccess::StoryChapter { chapter: 2 },
        is_base_game: true,
        economy_parity_mult: 1.0,
        ambient_mist: true,
        name_en: "Bamboo Mist Gorge",
        name_id: "Jurang Bambu Kabut",
        short_en: "BAMBOO",
        short_id: "BAMBU",
        vibe_en: "MISTY KARST",
        vibe_id: "JURANG KABUT",
        desc_en: "Sunlit bamboo grove, waterfall & jade fish.",
        desc_id: "Hutan bambu, air terjun & ikan giok.",
        emblem_sprite: "scenery_mini_bamboo",
        mountains_sprite: "scenery_bamboo_cliffs",
        bg_sprite: "scenery_bamboo_bg",
        dock_sprite: "scenery_rock_headland",
    },
    BiomeDef {
        id: BiomeId::CoralCove,
        access: BiomeAccess::StoryChapter { chapter: 3 },
        is_base_game: true,
        economy_parity_mult: 1.0,
        ambient_mist: false,
        name_en: "Coral Cove",
        name_id: "Teluk Karang",
        short_en: "CORAL",
        short_id: "KARANG",
        vibe_en: "SUNLIT REEF",
        vibe_id: "KARANG LAUT",
        desc_en: "Cliffside palms, bright reef corals & ocean life.",
        desc_id: "Tebing kelapa, terumbu karang & biota laut.",
        emblem_sprite: "scenery_mini_palm",
        mountains_sprite: "scenery_coral_islet",
        bg_sprite: "scenery_coral_bg",
        dock_sprite: "scenery_coral_cluster",
    },
    BiomeDef {
        id: BiomeId::MapleVale,
        access: BiomeAccess::StoryChapter { chapter: 4 },
        is_base_game: true,
        economy_parity_mult: 1.0,
        ambient_mist: true,
        name_en: "Maple Vale",
        name_id: "Lembah Maple",
        short_en: "MAPLE",
        short_id: "MAPLE",
        vibe_en: "AUTUMN VILLAGE",
        vibe_id: "DESA GUGUR",
        desc_en: "Golden hillside village, mirror lake & autumn wildlife.",
        desc_id: "Desa bukit maple, telaga cermin & satwa musim gugur.",
        emblem_sprite: "scenery_mini_maple",
        mountains_sprite: "scenery_maple_vale_bg",
        bg_sprite: "scenery_maple_vale_bg",
        dock_sprite: "prop_autumn_mini_dock",
    },
    BiomeDef {
        id: BiomeId::FrostpineValley,
        access: BiomeAccess::StoryChapter { chapter: 5 },
        is_base_game: true,
        economy_parity_mult: 1.0,
        ambient_mist: true,
        name_en: "Frostpine Valley",
        name_id: "Lembah Pinus Salju",
        short_en: "FROST",
        short_id: "SALJU",
        vibe_en: "ALPINE SNOWFALL",
        vibe_id: "PINUS SALJU",
        desc_en: "Snowy alpine pines, drifting mist & cozy winter wildlife.",
        desc_id: "Hutan pinus salju, kabut lembah & satwa musim dingin.",
        emblem_sprite: "scenery_mini_frostpine",
        mountains_sprite: "scenery_frostpine_far",
        bg_sprite: "scenery_frostpine_hero",
        dock_sprite: "prop_frost_mini_dock",
    },
];

pub fn biome_def(id: BiomeId) -> &'static BiomeDef {
    match id {
        BiomeId::CozyRiverbank => &BIOMES[0],
        BiomeId::BambooMistGorge => &BIOMES[1],
        BiomeId::CoralCove => &BIOMES[2],
        BiomeId::MapleVale => &BIOMES[3],
        BiomeId::FrostpineValley => &BIOMES[4],
    }
}

pub fn default_biome_id() -> String {
    BiomeId::CozyRiverbank.id().to_string()
}

pub fn default_unlocked_biomes() -> Vec<String> {
    BIOMES
        .iter()
        .filter(|b| matches!(b.access, BiomeAccess::Starter | BiomeAccess::FreeOpen))
        .map(|b| b.id.id().to_string())
        .collect()
}
