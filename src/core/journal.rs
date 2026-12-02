//! Feature 21 — "The Old Angler's Journal": Guided 4-Chapter Main Story, Grandpa's Letters,
//! Manual-Donation Cozy Bundles (Stardew Community Center style), Fishpedia Habitat Clues,
//! Smart Retroactive Migration, and Future-Proof Expedition Postcard DLC Arc Architecture.

use serde::{Deserialize, Serialize};

use crate::core::biome::BiomeId;
use crate::core::config::ItemDef;
use crate::core::i18n::Locale;
use crate::core::state::{GameState, SaveData};

/// Identifies a self-contained story progression arc.
/// Base game ships `MainJourney` (Chapters 1..4 across the 4 base biomes);
/// future Steam Scenery DLC packs plug in cleanly via `Expedition(BiomeId)` with
/// zero interference on Base Game 100% completion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(dead_code)]
pub enum StoryArcId {
    MainJourney,
    Expedition(BiomeId),
}

/// Backward-compatible persistent journal, bundle & milestone progress inside `SaveData`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct JournalSaveData {
    /// Claimed chapter IDs, e.g. `["ch1_riverbank", "ch2_bamboo"]`.
    #[serde(default)]
    pub claimed_chapters: Vec<String>,
    /// Read Grandpa Letter IDs, e.g. `["letter_ch1_intro"]`.
    #[serde(default)]
    pub read_letters: Vec<String>,
    /// Donated bundle slot keys (`"{bundle_id}:{slot_idx}"`, e.g. `"bnd_river:0"`).
    #[serde(default)]
    pub donated_bundle_slots: Vec<String>,
    /// Completed & claimed bundle IDs, e.g. `["bnd_river"]`.
    #[serde(default)]
    pub claimed_bundles: Vec<String>,
    /// Whether the Grand 4-Bundle Perfection reward has been claimed.
    #[serde(default)]
    pub grand_bundle_claimed: bool,
    /// Cumulative lifetime counters backing Chapter objectives.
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
    #[serde(default)]
    pub petted_frost_capybara: bool,
    #[serde(default)]
    pub petted_frost_bird: bool,
    /// One-time guard ensuring Smart Retroactive Migration runs cleanly once on pre-Feature-21 saves.
    #[serde(default)]
    pub migrated_v1: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct StoryLetterDef {
    pub id: &'static str,
    pub chapter_tag: &'static str,
    pub title_en: &'static str,
    pub title_id: &'static str,
    pub body_en: &'static str,
    pub body_id: &'static str,
    /// `None` = unlocked from day 1; `Some(ch_id)` = unlocked when `ch_id` is claimed.
    pub requires_chapter: Option<&'static str>,
}

impl StoryLetterDef {
    pub fn title(&self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => self.title_en,
            Locale::Id => self.title_id,
        }
    }

    pub fn body(&self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => self.body_en,
            Locale::Id => self.body_id,
        }
    }
}

pub const STORY_LETTERS: &[StoryLetterDef] = &[
    StoryLetterDef {
        id: "letter_ch1_intro",
        chapter_tag: "1",
        title_en: "Grandpa's Old Pier",
        title_id: "Dermaga Tua Kakek",
        body_en: "If you found this journal by the pines, the old skiff is yours. Focus gently, let the line drift, and mind the little green frog -- he remembers the hidden upstream bend.",
        body_id: "Jika kau temukan jurnal ini di tepi pinus, perahu tua itu milikmu. Fokuslah dengan tenang, biarkan kail mengalir, dan sapa kodok hijau itu -- ia hafal jalan ke hulu.",
        requires_chapter: None,
    },
    StoryLetterDef {
        id: "letter_ch2_bamboo",
        chapter_tag: "2",
        title_en: "Echoes in the Mist",
        title_id: "Gema di Balik Kabut",
        body_en: "Well done! Between the bottle scraps I drew the northern gorge. When rain or mist settles on the jade falls, rare fins rise to listen. Ready a sturdier boat for the southern sea.",
        body_id: "Bagus sekali! Di sobekan peta tergambar jurang bambu utara. Saat hujan atau kabut turun di air terjun giok, ikan langka akan muncul. Siapkan perahu lebih kuat untuk laut selatan.",
        requires_chapter: Some("ch1_riverbank"),
    },
    StoryLetterDef {
        id: "letter_ch3_coral",
        chapter_tag: "3",
        title_en: "Beyond the Reef Cliff",
        title_id: "Di Balik Tebing Karang",
        body_en: "Your Cedar Skiff can now brave the southern cliffs! Beneath the turquoise cove live glowing reef creatures. Craft a charm and fit a bow lantern before crossing the Eastern Strait.",
        body_id: "Perahu Cedarmu kini kuat menuju tebing selatan! Di bawah teluk biru hidup biota karang bercahaya. Rakit jimat dan pasang lentera perahu sebelum menyeberangi Selat Timur.",
        requires_chapter: Some("ch2_bamboo"),
    },
    StoryLetterDef {
        id: "letter_ch4_maple",
        chapter_tag: "4",
        title_en: "Lanterns of Maple Vale",
        title_id: "Lentera Lembah Maple",
        body_en: "Across the Eastern Strait lies my favorite autumn village. Greet the stag and the red fox by the mirror lake. Stay awhile -- under misty dusk, the Ember Lantern Koi still swims.",
        body_id: "Di seberang Selat Timur ada desa gugur favoritku. Sapalah rusa dan rubah merah di tepi telaga cermin. Singgahlah -- di senja berkabut, Koi Lentera Senja masih berenang.",
        requires_chapter: Some("ch3_coral"),
    },
    StoryLetterDef {
        id: "letter_finale",
        chapter_tag: "*",
        title_en: "Keeper of Codock Island",
        title_id: "Penjaga Pulau Codock",
        body_en: "Every shore on my map now bears your footsteps and calm hours of work. Yet beyond the northeast snow pass lies Frostpine Valley -- where a warm spring steams beneath snow-laden pines.",
        body_id: "Setiap tepian di petaku kini menyimpan jejak dan jam fokusmu. Namun di balik celah salju timur laut ada Lembah Pinus Salju -- tempat mata air hangat mengepul di bawah hutan pinus.",
        requires_chapter: Some("ch4_maple"),
    },
    StoryLetterDef {
        id: "letter_ch5_frostpine",
        chapter_tag: "5",
        title_en: "Winter Snowfall Pass",
        title_id: "Lembah Pinus Salju",
        body_en: "Bring a warm scarf and leave the skiff behind -- sit on the snowy cedar log beside the lantern. Greet the yuzu capybara and the tiny white snow fairy bird; under alpine mist swims the Frost Spirit Sturgeon.",
        body_id: "Bawa syal hangat dan duduklah di batang kayu salju dekat lentera. Sapa kapibara yuzu dan burung peri salju putih di dahan pinus; di balik kabut dingin berenang Sturgeon Roh Salju.",
        requires_chapter: Some("ch4_maple"),
    },
    StoryLetterDef {
        id: "letter_ch5_epilogue",
        chapter_tag: "+",
        title_en: "Stillness Beneath Snow",
        title_id: "Hening di Bawah Salju",
        body_en: "Even in the deepest winter valley, warmth gathers wherever you sit quietly and focus. From pines to reefs to snowy peaks, the river never rushes, yet always arrives. Proud of you, always.",
        body_id: "Bahkan di lembah salju terdalam, kehangatan tumbuh saat kau duduk tenang dan fokus. Dari pinus, karang, hingga puncak salju, sungai tak pernah terburu namun selalu sampai. Kakek bangga padamu.",
        requires_chapter: Some("ch5_frostpine"),
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectiveKind {
    FocusSessionsOrMinutes { sessions: u32, minutes: u32 },
    DiscoverBiomeSpecies { biome: BiomeId, count: u32 },
    RodLevel(u8),
    BoatLevel(u8),
    FrogOrBottle,
    OrdersClaimed(u32),
    ItemsCrafted(u32),
    TrophyCatches(u32),
    OwnAnyCharm,
    GreetMapleWildlife,
    GreetFrostpineWildlife,
    MythicOrRareCatches { rare_target: u32 },
    FocusMinutesAndBundles { minutes: u32, bundles: u32 },
}

#[derive(Debug, Clone, Copy)]
pub struct ChapterObjectiveDef {
    pub kind: ObjectiveKind,
    pub label_en: &'static str,
    pub label_id: &'static str,
}

impl ChapterObjectiveDef {
    pub fn label(&self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => self.label_en,
            Locale::Id => self.label_id,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct StoryChapterDef {
    pub id: &'static str,
    #[allow(dead_code)]
    pub arc: StoryArcId,
    pub chapter_num: u8,
    pub biome: BiomeId,
    pub title_en: &'static str,
    pub title_id: &'static str,
    pub intro_letter_id: &'static str,
    pub reward_letter_id: &'static str,
    pub unlocks_biome: Option<BiomeId>,
    pub reward_coins: u32,
    pub reward_bait_id: &'static str,
    pub reward_bait_qty: u32,
    pub reward_material: Option<(&'static str, u32)>,
    pub reward_gear_id: Option<&'static str>,
    pub reward_summary_en: &'static str,
    pub reward_summary_id: &'static str,
    pub objectives: &'static [ChapterObjectiveDef; 4],
}

impl StoryChapterDef {
    pub fn title(&self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => self.title_en,
            Locale::Id => self.title_id,
        }
    }

    pub fn reward_summary(&self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => self.reward_summary_en,
            Locale::Id => self.reward_summary_id,
        }
    }
}

const CH1_OBJS: [ChapterObjectiveDef; 4] = [
    ChapterObjectiveDef {
        kind: ObjectiveKind::FocusSessionsOrMinutes {
            sessions: 2,
            minutes: 50,
        },
        label_en: "2 Focus sessions (or 50m)",
        label_id: "2 Sesi Fokus (atau 50m)",
    },
    ChapterObjectiveDef {
        kind: ObjectiveKind::DiscoverBiomeSpecies {
            biome: BiomeId::CozyRiverbank,
            count: 5,
        },
        label_en: "Discover 5 Riverbank fish",
        label_id: "Temukan 5 ikan Sungai",
    },
    ChapterObjectiveDef {
        kind: ObjectiveKind::RodLevel(2),
        label_en: "Upgrade Wooden Rod Lv.2",
        label_id: "Upgrade Joran Kayu Lv.2",
    },
    ChapterObjectiveDef {
        kind: ObjectiveKind::FrogOrBottle,
        label_en: "Pet Si Kodock / get Bottle",
        label_id: "Elus Si Kodock / Botol",
    },
];

const CH2_OBJS: [ChapterObjectiveDef; 4] = [
    ChapterObjectiveDef {
        kind: ObjectiveKind::DiscoverBiomeSpecies {
            biome: BiomeId::BambooMistGorge,
            count: 5,
        },
        label_en: "Discover 5 Bamboo fish",
        label_id: "Temukan 5 ikan Bambu",
    },
    ChapterObjectiveDef {
        kind: ObjectiveKind::OrdersClaimed(3),
        label_en: "Claim 3 Daily Orders",
        label_id: "Klaim 3 Order Harian",
    },
    ChapterObjectiveDef {
        kind: ObjectiveKind::ItemsCrafted(2),
        label_en: "Craft 2 items at Bench",
        label_id: "Rakit 2 item di Bench",
    },
    ChapterObjectiveDef {
        kind: ObjectiveKind::BoatLevel(2),
        label_en: "Upgrade Cedar Skiff Lv.2",
        label_id: "Upgrade Perahu Cedar Lv.2",
    },
];

const CH3_OBJS: [ChapterObjectiveDef; 4] = [
    ChapterObjectiveDef {
        kind: ObjectiveKind::DiscoverBiomeSpecies {
            biome: BiomeId::CoralCove,
            count: 6,
        },
        label_en: "Discover 6 Coral fish",
        label_id: "Temukan 6 ikan Karang",
    },
    ChapterObjectiveDef {
        kind: ObjectiveKind::TrophyCatches(5),
        label_en: "Catch 5 Trophy fish (2-3*)",
        label_id: "Tangkap 5 ikan Trofi (2-3*)",
    },
    ChapterObjectiveDef {
        kind: ObjectiveKind::OwnAnyCharm,
        label_en: "Craft & own 1 Passive Charm",
        label_id: "Rakit 1 Jimat Pasif",
    },
    ChapterObjectiveDef {
        kind: ObjectiveKind::BoatLevel(3),
        label_en: "Upgrade Lantern Boat Lv.3",
        label_id: "Upgrade Sampan Lentera Lv.3",
    },
];

const CH4_OBJS: [ChapterObjectiveDef; 4] = [
    ChapterObjectiveDef {
        kind: ObjectiveKind::GreetMapleWildlife,
        label_en: "Pet Stag Deer & Red Fox",
        label_id: "Sapa Rusa & Rubah Merah",
    },
    ChapterObjectiveDef {
        kind: ObjectiveKind::DiscoverBiomeSpecies {
            biome: BiomeId::MapleVale,
            count: 7,
        },
        label_en: "Discover 7 Maple Vale fish",
        label_id: "Temukan 7 ikan Maple",
    },
    ChapterObjectiveDef {
        kind: ObjectiveKind::MythicOrRareCatches { rare_target: 8 },
        label_en: "Catch 1 Mythic (or 8 Rare)",
        label_id: "Tangkap 1 Mythic / 8 Rare",
    },
    ChapterObjectiveDef {
        kind: ObjectiveKind::FocusMinutesAndBundles {
            minutes: 600,
            bundles: 2,
        },
        label_en: "600m Focus & 2 Bundles",
        label_id: "600m Fokus & 2 Bundle",
    },
];

const CH5_OBJS: [ChapterObjectiveDef; 4] = [
    ChapterObjectiveDef {
        kind: ObjectiveKind::GreetFrostpineWildlife,
        label_en: "Pet Capybara & Snow Bird",
        label_id: "Sapa Kapibara & Burung Salju",
    },
    ChapterObjectiveDef {
        kind: ObjectiveKind::DiscoverBiomeSpecies {
            biome: BiomeId::FrostpineValley,
            count: 6,
        },
        label_en: "Discover 6 Frostpine fish",
        label_id: "Temukan 6 ikan Pinus Salju",
    },
    ChapterObjectiveDef {
        kind: ObjectiveKind::MythicOrRareCatches { rare_target: 10 },
        label_en: "Catch 1 Mythic (or 10 Rare)",
        label_id: "Tangkap 1 Mythic / 10 Rare",
    },
    ChapterObjectiveDef {
        kind: ObjectiveKind::FocusMinutesAndBundles {
            minutes: 750,
            bundles: 3,
        },
        label_en: "750m Focus & 3 Bundles",
        label_id: "750m Fokus & 3 Bundle",
    },
];

pub const STORY_CHAPTERS: &[StoryChapterDef] = &[
    StoryChapterDef {
        id: "ch1_riverbank",
        arc: StoryArcId::MainJourney,
        chapter_num: 1,
        biome: BiomeId::CozyRiverbank,
        title_en: "Ch.1: Roots by the River",
        title_id: "Bab 1: Akar Tepi Sungai",
        intro_letter_id: "letter_ch1_intro",
        reward_letter_id: "letter_ch2_bamboo",
        unlocks_biome: Some(BiomeId::BambooMistGorge),
        reward_coins: 50,
        reward_bait_id: "bait_moss",
        reward_bait_qty: 3,
        reward_material: None,
        reward_gear_id: None,
        reward_summary_en: "Unlock Bamboo Gorge +50C +3 Moss",
        reward_summary_id: "Buka Jurang Bambu +50C +3 Lumut",
        objectives: &CH1_OBJS,
    },
    StoryChapterDef {
        id: "ch2_bamboo",
        arc: StoryArcId::MainJourney,
        chapter_num: 2,
        biome: BiomeId::BambooMistGorge,
        title_en: "Ch.2: Whispers in Bamboo",
        title_id: "Bab 2: Bisikan Bambu",
        intro_letter_id: "letter_ch2_bamboo",
        reward_letter_id: "letter_ch3_coral",
        unlocks_biome: Some(BiomeId::CoralCove),
        reward_coins: 80,
        reward_bait_id: "bait_firefly",
        reward_bait_qty: 2,
        reward_material: Some(("mat_river_pearl", 2)),
        reward_gear_id: None,
        reward_summary_en: "Unlock Coral Cove +80C +2 Pearl",
        reward_summary_id: "Buka Teluk Karang +80C +2 Mutiara",
        objectives: &CH2_OBJS,
    },
    StoryChapterDef {
        id: "ch3_coral",
        arc: StoryArcId::MainJourney,
        chapter_num: 3,
        biome: BiomeId::CoralCove,
        title_en: "Ch.3: Lanterns on the Reef",
        title_id: "Bab 3: Lentera di Karang",
        intro_letter_id: "letter_ch3_coral",
        reward_letter_id: "letter_ch4_maple",
        unlocks_biome: Some(BiomeId::MapleVale),
        reward_coins: 120,
        reward_bait_id: "bait_star",
        reward_bait_qty: 2,
        reward_material: Some(("mat_golden_scale", 1)),
        reward_gear_id: None,
        reward_summary_en: "Unlock Maple Vale +120C +2 Star",
        reward_summary_id: "Buka Lembah Maple +120C +2 Bintang",
        objectives: &CH3_OBJS,
    },
    StoryChapterDef {
        id: "ch4_maple",
        arc: StoryArcId::MainJourney,
        chapter_num: 4,
        biome: BiomeId::MapleVale,
        title_en: "Ch.4: Autumn Harvest Finale",
        title_id: "Bab 4: Panen Musim Gugur",
        intro_letter_id: "letter_ch4_maple",
        reward_letter_id: "letter_finale",
        unlocks_biome: Some(BiomeId::FrostpineValley),
        reward_coins: 200,
        reward_bait_id: "bait_star",
        reward_bait_qty: 3,
        reward_material: None,
        reward_gear_id: Some("hat_keeper_crown"),
        reward_summary_en: "Unlock Frostpine + Crown +200C",
        reward_summary_id: "Buka Salju + Mahkota +200C",
        objectives: &CH4_OBJS,
    },
    StoryChapterDef {
        id: "ch5_frostpine",
        arc: StoryArcId::MainJourney,
        chapter_num: 5,
        biome: BiomeId::FrostpineValley,
        title_en: "Ch.5: Stillness of Frostpine",
        title_id: "Bab 5: Hening Pinus Salju",
        intro_letter_id: "letter_ch5_frostpine",
        reward_letter_id: "letter_ch5_epilogue",
        unlocks_biome: None,
        reward_coins: 250,
        reward_bait_id: "bait_star",
        reward_bait_qty: 4,
        reward_material: Some(("mat_golden_scale", 2)),
        reward_gear_id: None,
        reward_summary_en: "Epilogue +250C +4 Star +2 Scale",
        reward_summary_id: "Epilog +250C +4 Btg +2 Sisik",
        objectives: &CH5_OBJS,
    },
];

// =============================================================================
// COZY BUNDLES (Manual Donation ala Stardew Valley Community Center)
// =============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BundleItemKind {
    Fish { item_id: &'static str },
    Material { mat_id: &'static str, qty: u32 },
}

#[derive(Debug, Clone, Copy)]
pub struct BundleSlotDef {
    pub kind: BundleItemKind,
    pub hint_en: &'static str,
    pub hint_id: &'static str,
}

impl BundleSlotDef {
    pub fn sprite_id(&self) -> &'static str {
        match self.kind {
            BundleItemKind::Fish { item_id } => item_id,
            BundleItemKind::Material { mat_id, .. } => mat_id,
        }
    }

    pub fn hint(&self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => self.hint_en,
            Locale::Id => self.hint_id,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CozyBundleDef {
    pub id: &'static str,
    #[allow(dead_code)]
    pub arc: StoryArcId,
    pub biome: BiomeId,
    pub name_en: &'static str,
    pub name_id: &'static str,
    pub slots: [BundleSlotDef; 4],
    pub reward_gear_id: &'static str,
    pub reward_coins: u32,
    pub reward_bait_id: &'static str,
    pub reward_bait_qty: u32,
    pub reward_label_en: &'static str,
    pub reward_label_id: &'static str,
}

impl CozyBundleDef {
    pub fn name(&self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => self.name_en,
            Locale::Id => self.name_id,
        }
    }

    pub fn reward_label(&self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => self.reward_label_en,
            Locale::Id => self.reward_label_id,
        }
    }

    pub fn slot_key(&self, slot_idx: usize) -> String {
        format!("{}:{}", self.id, slot_idx)
    }
}

pub const COZY_BUNDLES: &[CozyBundleDef] = &[
    CozyBundleDef {
        id: "bnd_river",
        arc: StoryArcId::MainJourney,
        biome: BiomeId::CozyRiverbank,
        name_en: "Riverbank Heritage",
        name_id: "Warisan Sungai",
        slots: [
            BundleSlotDef {
                kind: BundleItemKind::Fish { item_id: "fish_carp" },
                hint_en: "Riverbank: Any time",
                hint_id: "Sungai: Kapan saja",
            },
            BundleSlotDef {
                kind: BundleItemKind::Fish { item_id: "fish_trout" },
                hint_en: "Riverbank: Morning",
                hint_id: "Sungai: Pagi hari",
            },
            BundleSlotDef {
                kind: BundleItemKind::Fish { item_id: "fish_eel" },
                hint_en: "Riverbank: Night + Rain",
                hint_id: "Sungai: Malam + Hujan",
            },
            BundleSlotDef {
                kind: BundleItemKind::Material {
                    mat_id: "mat_river_moss",
                    qty: 3,
                },
                hint_en: "Drops in Breezy & Rain",
                hint_id: "Drop saat Sejuk & Hujan",
            },
        ],
        reward_gear_id: "bobber_lily",
        reward_coins: 60,
        reward_bait_id: "bait_firefly",
        reward_bait_qty: 2,
        reward_label_en: "Lily Float +60C +2 Firefly",
        reward_label_id: "Lili Float +60C +2 Kunang",
    },
    CozyBundleDef {
        id: "bnd_bamboo",
        arc: StoryArcId::MainJourney,
        biome: BiomeId::BambooMistGorge,
        name_en: "Misty Gorge Zen",
        name_id: "Zen Jurang Bambu",
        slots: [
            BundleSlotDef {
                kind: BundleItemKind::Fish {
                    item_id: "fish_jade_goby",
                },
                hint_en: "Bamboo: Morning + Rain",
                hint_id: "Bambu: Pagi + Hujan",
            },
            BundleSlotDef {
                kind: BundleItemKind::Fish {
                    item_id: "fish_emerald_perch",
                },
                hint_en: "Bamboo: Morning",
                hint_id: "Bambu: Pagi hari",
            },
            BundleSlotDef {
                kind: BundleItemKind::Fish {
                    item_id: "fish_gorge_crab",
                },
                hint_en: "Bamboo: Evening + Rain",
                hint_id: "Bambu: Sore + Hujan",
            },
            BundleSlotDef {
                kind: BundleItemKind::Material {
                    mat_id: "mat_glow_pebble",
                    qty: 2,
                },
                hint_en: "Drops Eve/Night/Mist",
                hint_id: "Drop Sore/Malam/Kabut",
            },
        ],
        reward_gear_id: "decor_teapot",
        reward_coins: 80,
        reward_bait_id: "bait_star",
        reward_bait_qty: 2,
        reward_label_en: "Zen Teapot +80C +2 Star",
        reward_label_id: "Teko Zen +80C +2 Bintang",
    },
    CozyBundleDef {
        id: "bnd_coral",
        arc: StoryArcId::MainJourney,
        biome: BiomeId::CoralCove,
        name_en: "Coral Reef Treasury",
        name_id: "Khazanah Karang",
        slots: [
            BundleSlotDef {
                kind: BundleItemKind::Fish {
                    item_id: "fish_clownfish",
                },
                hint_en: "Coral Cove: Daytime",
                hint_id: "Teluk Karang: Siang",
            },
            BundleSlotDef {
                kind: BundleItemKind::Fish {
                    item_id: "fish_reef_squid",
                },
                hint_en: "Coral Cove: Evening",
                hint_id: "Teluk Karang: Sore",
            },
            BundleSlotDef {
                kind: BundleItemKind::Fish {
                    item_id: "fish_seahorse",
                },
                hint_en: "Coral: Night + Misty",
                hint_id: "Karang: Malam + Kabut",
            },
            BundleSlotDef {
                kind: BundleItemKind::Material {
                    mat_id: "mat_river_pearl",
                    qty: 2,
                },
                hint_en: "2-3* Fish & Daily Orders",
                hint_id: "Ikan 2-3* & Order Harian",
            },
        ],
        reward_gear_id: "bobber_shell",
        reward_coins: 100,
        reward_bait_id: "bait_star",
        reward_bait_qty: 2,
        reward_label_en: "Shell Float +100C +2 Star",
        reward_label_id: "Kerang Float +100C +2 Btg",
    },
    CozyBundleDef {
        id: "bnd_maple",
        arc: StoryArcId::MainJourney,
        biome: BiomeId::MapleVale,
        name_en: "Autumn Harvest Hearth",
        name_id: "Hangat Musim Gugur",
        slots: [
            BundleSlotDef {
                kind: BundleItemKind::Fish {
                    item_id: "fish_amber_bitterling",
                },
                hint_en: "Maple Vale: Morning",
                hint_id: "Maple: Pagi hari",
            },
            BundleSlotDef {
                kind: BundleItemKind::Fish {
                    item_id: "fish_autumn_crayfish",
                },
                hint_en: "Maple: Evening + Rain",
                hint_id: "Maple: Sore + Hujan",
            },
            BundleSlotDef {
                kind: BundleItemKind::Fish {
                    item_id: "fish_harvest_salmon",
                },
                hint_en: "Maple: Luck + Firefly",
                hint_id: "Maple: Hoki + Kunang",
            },
            BundleSlotDef {
                kind: BundleItemKind::Material {
                    mat_id: "mat_golden_scale",
                    qty: 1,
                },
                hint_en: "Rare Fish & River Frenzy",
                hint_id: "Ikan Rare & River Frenzy",
            },
        ],
        reward_gear_id: "decor_maple_lamp",
        reward_coins: 150,
        reward_bait_id: "bait_star",
        reward_bait_qty: 3,
        reward_label_en: "Maple Lamp +150C +3 Star",
        reward_label_id: "Lentera Maple +150C +3 Btg",
    },
    CozyBundleDef {
        id: "bnd_frostpine",
        arc: StoryArcId::MainJourney,
        biome: BiomeId::FrostpineValley,
        name_en: "Frostpine Winter Hearth",
        name_id: "Hangat Pinus Salju",
        slots: [
            BundleSlotDef {
                kind: BundleItemKind::Fish {
                    item_id: "fish_snow_smelt",
                },
                hint_en: "Frostpine: Any / Rain",
                hint_id: "Salju: Bebas / Hujan",
            },
            BundleSlotDef {
                kind: BundleItemKind::Fish {
                    item_id: "fish_alpine_char",
                },
                hint_en: "Frostpine: Morning",
                hint_id: "Salju: Pagi hari",
            },
            BundleSlotDef {
                kind: BundleItemKind::Fish {
                    item_id: "fish_aurora_trout",
                },
                hint_en: "Frostpine: Mist + Luck",
                hint_id: "Salju: Kabut + Hoki",
            },
            BundleSlotDef {
                kind: BundleItemKind::Material {
                    mat_id: "mat_glow_pebble",
                    qty: 3,
                },
                hint_en: "Drops Eve/Night/Mist",
                hint_id: "Drop Sore/Malam/Kabut",
            },
        ],
        reward_gear_id: "decor_yuzu_tub",
        reward_coins: 160,
        reward_bait_id: "bait_star",
        reward_bait_qty: 3,
        reward_label_en: "Yuzu Tub +160C +3 Star",
        reward_label_id: "Bak Yuzu +160C +3 Btg",
    },
];

pub const GRAND_BUNDLE_REWARD_GEAR: &str = "outer_heritage";

pub fn find_chapter(id: &str) -> Option<&'static StoryChapterDef> {
    STORY_CHAPTERS.iter().find(|c| c.id == id)
}

pub fn find_letter(id: &str) -> Option<&'static StoryLetterDef> {
    STORY_LETTERS.iter().find(|l| l.id == id)
}

pub fn find_bundle(id: &str) -> Option<&'static CozyBundleDef> {
    COZY_BUNDLES.iter().find(|b| b.id == id)
}

// =============================================================================
// OBJECTIVE EVALUATION & CHAPTER HELPERS
// =============================================================================

/// Evaluate `(current_value, target_value, is_done)` for a single Chapter objective.
pub fn eval_objective(state: &GameState, kind: ObjectiveKind) -> (u32, u32, bool) {
    match kind {
        ObjectiveKind::FocusSessionsOrMinutes { sessions, minutes } => {
            let s = state.save.stats.completed_sessions;
            let m = state.save.stats.total_focus_minutes;
            let done = s >= sessions || m >= minutes;
            if done {
                (sessions, sessions, true)
            } else {
                (s.min(sessions), sessions, false)
            }
        }
        ObjectiveKind::DiscoverBiomeSpecies { biome, count } => {
            let cur = state.discovered_fish_in_biome(biome) as u32;
            (cur.min(count), count, cur >= count)
        }
        ObjectiveKind::RodLevel(req) => {
            let cur = state.save.rod_level as u32;
            let target = req as u32;
            (cur.min(target), target, state.save.rod_level >= req)
        }
        ObjectiveKind::BoatLevel(req) => {
            let cur = state.save.boat_level as u32;
            let target = req as u32;
            (cur.min(target), target, state.save.boat_level >= req)
        }
        ObjectiveKind::FrogOrBottle => {
            let bottle_caught = state
                .save
                .collection
                .get("loot_bottle")
                .map(|e| e.caught_count > 0)
                .unwrap_or(false);
            let done = state.save.stats.frog_blessings > 0 || bottle_caught;
            (if done { 1 } else { 0 }, 1, done)
        }
        ObjectiveKind::OrdersClaimed(req) => {
            let cur = state.save.journal.orders_claimed_total;
            (cur.min(req), req, cur >= req)
        }
        ObjectiveKind::ItemsCrafted(req) => {
            let cur = state.save.journal.items_crafted_total;
            (cur.min(req), req, cur >= req)
        }
        ObjectiveKind::TrophyCatches(req) => {
            let cur = state.save.journal.trophy_catches_total;
            (cur.min(req), req, cur >= req)
        }
        ObjectiveKind::OwnAnyCharm => {
            let owned = ["charm_frog_bell", "charm_raindrop", "charm_golden_lure"]
                .iter()
                .any(|id| state.is_gear_unlocked(id));
            (if owned { 1 } else { 0 }, 1, owned)
        }
        ObjectiveKind::GreetMapleWildlife => {
            let mut cur = 0u32;
            if state.save.journal.petted_maple_deer {
                cur += 1;
            }
            if state.save.journal.petted_maple_fox {
                cur += 1;
            }
            (cur, 2, cur >= 2)
        }
        ObjectiveKind::GreetFrostpineWildlife => {
            let mut cur = 0u32;
            if state.save.journal.petted_frost_capybara {
                cur += 1;
            }
            if state.save.journal.petted_frost_bird {
                cur += 1;
            }
            (cur, 2, cur >= 2)
        }
        ObjectiveKind::MythicOrRareCatches { rare_target } => {
            let has_mythic = state.cfg.items.iter().any(|it| {
                it.rarity == "Mythic"
                    && state
                        .save
                        .collection
                        .get(&it.id)
                        .map(|e| e.caught_count > 0)
                        .unwrap_or(false)
            });
            if has_mythic {
                (rare_target, rare_target, true)
            } else {
                let cur = state.save.journal.rare_or_mythic_catches_total;
                (cur.min(rare_target), rare_target, cur >= rare_target)
            }
        }
        ObjectiveKind::FocusMinutesAndBundles { minutes, bundles } => {
            let mins_ok = state.save.stats.total_focus_minutes >= minutes;
            let b_cur = state.save.journal.claimed_bundles.len() as u32;
            let done = mins_ok && b_cur >= bundles;
            let pct_cur = ((state.save.stats.total_focus_minutes.min(minutes) * 50) / minutes.max(1))
                + ((b_cur.min(bundles) * 50) / bundles.max(1));
            (pct_cur.min(100), 100, done)
        }
    }
}

pub fn is_chapter_claimed(save: &SaveData, chapter_id: &str) -> bool {
    save.journal.claimed_chapters.iter().any(|id| id == chapter_id)
}

pub fn is_chapter_unlocked(save: &SaveData, chapter: &StoryChapterDef) -> bool {
    match chapter.chapter_num {
        1 => true,
        n => STORY_CHAPTERS
            .iter()
            .find(|c| c.chapter_num == n - 1)
            .map(|prev| is_chapter_claimed(save, prev.id))
            .unwrap_or(true),
    }
}

pub fn is_chapter_ready_to_claim(state: &GameState, chapter: &StoryChapterDef) -> bool {
    if is_chapter_claimed(&state.save, chapter.id) || !is_chapter_unlocked(&state.save, chapter) {
        return false;
    }
    chapter
        .objectives
        .iter()
        .all(|obj| eval_objective(state, obj.kind).2)
}

pub fn is_letter_unlocked(save: &SaveData, letter: &StoryLetterDef) -> bool {
    match letter.requires_chapter {
        None => true,
        Some(ch_id) => is_chapter_claimed(save, ch_id),
    }
}

pub fn is_letter_unread(save: &SaveData, letter: &StoryLetterDef) -> bool {
    is_letter_unlocked(save, letter) && !save.journal.read_letters.iter().any(|id| id == letter.id)
}

#[allow(dead_code)]
pub fn is_base_story_complete(save: &SaveData) -> bool {
    is_chapter_claimed(save, "ch4_maple")
}

// =============================================================================
// FISHPEDIA HABITAT CLUES (Derived Directly from `game_config.json` + Fishing Rules)
// =============================================================================

/// Exact bottom-dweller species boosted +25% by `CozyRain` in `src/core/fishing.rs`.
fn is_rain_boosted(item_id: &str) -> bool {
    matches!(
        item_id,
        "fish_catfish"
            | "fish_loach"
            | "fish_eel"
            | "fish_turtle"
            | "fish_mist_loach"
            | "fish_gorge_crab"
            | "fish_bamboo_eel"
            | "fish_jade_goby"
            | "fish_reef_crab"
            | "fish_copper_loach"
            | "fish_autumn_crayfish"
            | "fish_snow_smelt"
            | "fish_glacier_crayfish"
    )
}

/// Exact rare/mystical species boosted +30% by `Misty` weather in `src/core/fishing.rs`.
fn is_mist_boosted(item_id: &str) -> bool {
    matches!(
        item_id,
        "fish_koi"
            | "fish_arowana"
            | "fish_golden_carp"
            | "fish_spirit_koi"
            | "fish_cloud_koi"
            | "fish_mist_dragon"
            | "fish_seahorse"
            | "fish_lionfish"
            | "fish_pearl_manta"
            | "fish_golden_medaka"
            | "fish_harvest_salmon"
            | "fish_ember_koi"
            | "fish_winter_grayling"
            | "fish_aurora_trout"
            | "fish_celestial_sturgeon"
    )
}

/// Returns `(time_weather_clue, bait_luck_clue)` for Fishpedia & Bundle Inspector.
/// Pure ASCII for crisp 5x7 pixel font rendering, zero duplication with `game_config.json`.
pub fn habitat_clue(item: &ItemDef, locale: Locale) -> (String, &'static str) {
    if !item.is_fish {
        return match locale {
            Locale::En => ("Any shore".to_string(), "Drifts while focusing"),
            Locale::Id => ("Semua lokasi".to_string(), "Hanyut saat fokus"),
        };
    }

    let time_part = match (item.time_bonus.as_str(), locale) {
        ("morning_10" | "morning_20", Locale::En) => "Morning",
        ("morning_10" | "morning_20", Locale::Id) => "Pagi",
        ("day_15", Locale::En) => "Daytime",
        ("day_15", Locale::Id) => "Siang",
        ("evening_25", Locale::En) => "Evening",
        ("evening_25", Locale::Id) => "Sore",
        ("night_15" | "night_25", Locale::En) => "Night",
        ("night_15" | "night_25", Locale::Id) => "Malam",
        (_, Locale::En) => "Any time",
        (_, Locale::Id) => "Kapan saja",
    };

    let weather_suffix = if is_rain_boosted(&item.id) {
        match locale {
            Locale::En => " +Rain",
            Locale::Id => " +Hujan",
        }
    } else if is_mist_boosted(&item.id) {
        match locale {
            Locale::En => " +Mist",
            Locale::Id => " +Kabut",
        }
    } else {
        ""
    };

    let line1 = if !weather_suffix.is_empty()
        && matches!(item.time_bonus.as_str(), "none" | "luck_boosted" | "luck_strong")
    {
        match (is_rain_boosted(&item.id), locale) {
            (true, Locale::En) => "Cozy Rain".to_string(),
            (true, Locale::Id) => "Hujan".to_string(),
            (false, Locale::En) => "Misty".to_string(),
            (false, Locale::Id) => "Berkabut".to_string(),
        }
    } else {
        format!("{}{}", time_part, weather_suffix)
    };

    let line2 = match (item.time_bonus.as_str(), locale) {
        ("luck_strong", Locale::En) => "Star Bait + Luck",
        ("luck_strong", Locale::Id) => "Umpan Bintang+Hoki",
        ("luck_boosted", Locale::En) => "Firefly / Luck",
        ("luck_boosted", Locale::Id) => "Kunang / Hoki",
        (_, Locale::En) if item.rarity == "Rare" => "Firefly Bait helps",
        (_, Locale::Id) if item.rarity == "Rare" => "Coba Umpan Kunang",
        (_, Locale::En) => "Any bait",
        (_, Locale::Id) => "Umpan bebas",
    };

    (line1, line2)
}

// =============================================================================
// SMART RETROACTIVE MIGRATION & MONOTONIC CLOUD SAVE MERGE
// =============================================================================

/// Smart Retroactive Migration for pre-Feature-21 saves:
/// 1. Preserves all previously visited / discovered biomes so existing players are NEVER locked out.
/// 2. Backfills lifetime counters (`trophy_catches_total`, `rare_or_mythic_catches_total`,
///    `items_crafted_total`, `orders_claimed_total`) from existing collection/gear/orders evidence.
/// 3. Keeps Grandpa's Letters unread and completed Chapters ready to claim so returning players
///    enjoy the full story & rewards!
pub fn migrate_legacy_save_journal(save: &mut SaveData, cfg: &crate::core::config::GameConfig) -> bool {
    if save.journal.migrated_v1 {
        return false;
    }

    // 1. Always keep active_biome and any biome with >=1 discovered native fish unlocked!
    if !save.active_biome.is_empty() && !save.unlocked_biomes.contains(&save.active_biome) {
        save.unlocked_biomes.push(save.active_biome.clone());
    }
    for biome in BiomeId::ALL {
        let has_fish = cfg.fish_for_biome(biome.id()).into_iter().any(|it| {
            save.collection
                .get(&it.id)
                .map(|e| e.caught_count > 0)
                .unwrap_or(false)
        });
        if has_fish && !save.unlocked_biomes.iter().any(|id| id == biome.id()) {
            save.unlocked_biomes.push(biome.id().to_string());
        }
    }

    // 2. Backfill lifetime trophy catches from collection best grades & basket items
    let trophy_species = save
        .collection
        .values()
        .filter(|e| e.best_grade >= 2)
        .count() as u32;
    let basket_trophies = save
        .basket
        .iter()
        .filter(|b| b.effective_grade() >= 2)
        .count() as u32;
    save.journal.trophy_catches_total = save
        .journal
        .trophy_catches_total
        .max(trophy_species.max(basket_trophies));

    // 3. Backfill rare/mythic catches from collection counts
    let rare_sum: u32 = cfg
        .items
        .iter()
        .filter(|it| matches!(it.rarity.as_str(), "Rare" | "Mythic"))
        .map(|it| {
            save.collection
                .get(&it.id)
                .map(|e| e.caught_count)
                .unwrap_or(0)
        })
        .sum();
    save.journal.rare_or_mythic_catches_total = save.journal.rare_or_mythic_catches_total.max(rare_sum);

    // 4. Backfill crafted items from unlocked non-starter craftable gear
    let crafted_owned = crate::core::crafting::CRAFT_RECIPES
        .iter()
        .filter(|r| match r.output {
            crate::core::crafting::CraftOutput::Gear { gear_id } => {
                save.unlocked_gear.iter().any(|g| g == gear_id)
            }
            _ => false,
        })
        .count() as u32;
    save.journal.items_crafted_total = save.journal.items_crafted_total.max(crafted_owned);

    // 5. Backfill claimed daily orders from current order ledger
    let claimed_orders = save.daily_orders.iter().filter(|o| o.claimed).count() as u32;
    save.journal.orders_claimed_total = save.journal.orders_claimed_total.max(claimed_orders);

    save.journal.migrated_v1 = true;
    true
}

/// Monotonically merges `other`'s journal, bundle donations, unlocked biomes & gear into `target`
/// so multi-PC cloud sync NEVER drops a completed chapter, read letter, or donated bundle slot!
pub fn merge_monotonic_journal(target: &mut SaveData, other: &SaveData) {
    let union_vec = |dst: &mut Vec<String>, src: &[String]| {
        for s in src {
            if !dst.iter().any(|x| x == s) {
                dst.push(s.clone());
            }
        }
    };
    union_vec(&mut target.unlocked_biomes, &other.unlocked_biomes);
    union_vec(&mut target.unlocked_gear, &other.unlocked_gear);
    union_vec(
        &mut target.journal.claimed_chapters,
        &other.journal.claimed_chapters,
    );
    union_vec(&mut target.journal.read_letters, &other.journal.read_letters);
    union_vec(
        &mut target.journal.donated_bundle_slots,
        &other.journal.donated_bundle_slots,
    );
    union_vec(
        &mut target.journal.claimed_bundles,
        &other.journal.claimed_bundles,
    );
    target.journal.grand_bundle_claimed |= other.journal.grand_bundle_claimed;
    target.journal.orders_claimed_total = target
        .journal
        .orders_claimed_total
        .max(other.journal.orders_claimed_total);
    target.journal.items_crafted_total = target
        .journal
        .items_crafted_total
        .max(other.journal.items_crafted_total);
    target.journal.trophy_catches_total = target
        .journal
        .trophy_catches_total
        .max(other.journal.trophy_catches_total);
    target.journal.rare_or_mythic_catches_total = target
        .journal
        .rare_or_mythic_catches_total
        .max(other.journal.rare_or_mythic_catches_total);
    target.journal.petted_maple_deer |= other.journal.petted_maple_deer;
    target.journal.petted_maple_fox |= other.journal.petted_maple_fox;
    target.journal.petted_frost_capybara |= other.journal.petted_frost_capybara;
    target.journal.petted_frost_bird |= other.journal.petted_frost_bird;
    target.journal.migrated_v1 |= other.journal.migrated_v1;
}
