//! Phase 4B & 4C — Passive Crafting Materials, Tackle Bench Recipes,
//! Passive Charms, and Live Diorama Cosmetics (Hats, Bobbers, Dock Decor).

use crate::core::i18n::Locale;
use crate::core::state::{TimeOfDay, WeatherKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GearCategory {
    Charm,
    Hat,
    Bobber,
    Decor,
}

impl GearCategory {
    pub fn short_tag(self, locale: Locale) -> &'static str {
        match (self, locale) {
            (GearCategory::Charm, Locale::En) => "CHARM",
            (GearCategory::Charm, Locale::Id) => "JIMAT",
            (GearCategory::Hat, Locale::En) => "HAT",
            (GearCategory::Hat, Locale::Id) => "TOPI",
            (GearCategory::Bobber, Locale::En) => "FLOAT",
            (GearCategory::Bobber, Locale::Id) => "PLMPG",
            (GearCategory::Decor, Locale::En) => "DOCK",
            (GearCategory::Decor, Locale::Id) => "DERMG",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MaterialDef {
    pub id: &'static str,
    pub sprite_id: &'static str,
    pub name_en: &'static str,
    pub name_id: &'static str,
    pub hint_en: &'static str,
    pub hint_id: &'static str,
}

impl MaterialDef {
    pub fn name(&self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => self.name_en,
            Locale::Id => self.name_id,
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
pub struct GearItemDef {
    pub id: &'static str,
    pub category: GearCategory,
    pub sprite_id: &'static str,
    pub name_en: &'static str,
    pub name_id: &'static str,
    pub desc_en: &'static str,
    pub desc_id: &'static str,
    pub default_unlocked: bool,
}

impl GearItemDef {
    pub fn name(&self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => self.name_en,
            Locale::Id => self.name_id,
        }
    }

    pub fn desc(&self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => self.desc_en,
            Locale::Id => self.desc_id,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CraftCategory {
    Bait,
    Charm,
    Style,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CraftOutput {
    Bait { bait_id: &'static str, qty: u32 },
    Gear { gear_id: &'static str },
}

#[derive(Debug, Clone, Copy)]
pub struct CraftRecipeDef {
    pub id: &'static str,
    pub category: CraftCategory,
    pub sprite_id: &'static str,
    pub name_en: &'static str,
    pub name_id: &'static str,
    pub desc_en: &'static str,
    pub desc_id: &'static str,
    pub ingredients: &'static [(&'static str, u32)],
    pub output: CraftOutput,
}

impl CraftRecipeDef {
    pub fn name(&self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => self.name_en,
            Locale::Id => self.name_id,
        }
    }

    pub fn desc(&self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => self.desc_en,
            Locale::Id => self.desc_id,
        }
    }
}

pub const MATERIALS: &[MaterialDef] = &[
    MaterialDef {
        id: "mat_driftwood",
        sprite_id: "mat_driftwood",
        name_en: "Driftwood",
        name_id: "Kayu Apung",
        hint_en: "Found while fishing & focusing.",
        hint_id: "Bonus dari mancing & fokus.",
    },
    MaterialDef {
        id: "mat_river_moss",
        sprite_id: "mat_river_moss",
        name_en: "River Moss",
        name_id: "Lumut Sungai",
        hint_en: "Thrives in Breezy & Rainy river.",
        hint_id: "Banyak saat sejuk & hujan.",
    },
    MaterialDef {
        id: "mat_glow_pebble",
        sprite_id: "mat_glow_pebble",
        name_en: "Glow Pebble",
        name_id: "Batu Pijar",
        hint_en: "Shines at Evening, Night & Mist.",
        hint_id: "Sering muncul sore/malam/kabut.",
    },
    MaterialDef {
        id: "mat_river_pearl",
        sprite_id: "mat_river_pearl",
        name_en: "River Pearl",
        name_id: "Mutiara Air",
        hint_en: "Dropped by 2-3* fish & Orders.",
        hint_id: "Bonus ikan 2-3* & Order harian.",
    },
    MaterialDef {
        id: "mat_golden_scale",
        sprite_id: "mat_golden_scale",
        name_en: "Golden Scale",
        name_id: "Sisik Emas",
        hint_en: "Rare drop on Rare fish & Frenzy.",
        hint_id: "Langka saat ikan Rare & Frenzy.",
    },
];

pub const GEAR_ITEMS: &[GearItemDef] = &[
    // --- Passive Charms (1 equippable charm slot) ---
    GearItemDef {
        id: "charm_frog_bell",
        category: GearCategory::Charm,
        sprite_id: "charm_frog_bell",
        name_en: "Frog Bell",
        name_id: "Lonceng Kodok",
        desc_en: "Si Kodock visits +35% faster; 4x Bless!",
        desc_id: "Si Kodock +35% rajin; Berkah 4x!",
        default_unlocked: false,
    },
    GearItemDef {
        id: "charm_raindrop",
        category: GearCategory::Charm,
        sprite_id: "charm_raindrop",
        name_en: "Raindrop Charm",
        name_id: "Jimat Hujan",
        desc_en: "+12% Luck & +15% spd in Rain/Mist.",
        desc_id: "+12% Hoki & +15% cepat Hujan/Kabut.",
        default_unlocked: false,
    },
    GearItemDef {
        id: "charm_golden_lure",
        category: GearCategory::Charm,
        sprite_id: "charm_golden_lure",
        name_en: "Golden Lure",
        name_id: "Umpan Emas",
        desc_en: "+10% weight on every catch (more 3*!).",
        desc_id: "+10% berat tiap tangkapan (sering 3*!).",
        default_unlocked: false,
    },
    // --- Angler Hats (1 slot, rendered live on Angler in Diorama & Promenade!) ---
    GearItemDef {
        id: "hat_straw",
        category: GearCategory::Hat,
        sprite_id: "hat_straw",
        name_en: "Bucket Hat",
        name_id: "Topi Kanvas",
        desc_en: "Classic cream angler bucket hat.",
        desc_id: "Topi klasik pemancing yang nyaman.",
        default_unlocked: true,
    },
    GearItemDef {
        id: "hat_rainhood",
        category: GearCategory::Hat,
        sprite_id: "hat_rainhood",
        name_en: "Raincoat Hood",
        name_id: "Topi Hujan",
        desc_en: "Warm golden sou'wester for cozy rain.",
        desc_id: "Topi hujan emas hangat anti gerimis.",
        default_unlocked: false,
    },
    GearItemDef {
        id: "hat_bamboo",
        category: GearCategory::Hat,
        sprite_id: "hat_bamboo",
        name_en: "Bamboo Caping",
        name_id: "Caping Bambu",
        desc_en: "Wide woven bamboo hat for sunlit days.",
        desc_id: "Caping bambu anyaman teduh di sungai.",
        default_unlocked: false,
    },
    GearItemDef {
        id: "hat_beanie",
        category: GearCategory::Hat,
        sprite_id: "hat_beanie",
        name_en: "Cozy Beanie",
        name_id: "Kupluk Rajut",
        desc_en: "Snug coral knit beanie with pom-pom.",
        desc_id: "Kupluk rajut hangat berpom-pom lucu.",
        default_unlocked: false,
    },
    // --- Custom Bobbers (1 slot, rendered live in Diorama & Promenade!) ---
    GearItemDef {
        id: "bobber_classic",
        category: GearCategory::Bobber,
        sprite_id: "prop_bobber",
        name_en: "Classic Float",
        name_id: "Pelampung Ori",
        desc_en: "Trusty red-and-cream wooden bobber.",
        desc_id: "Pelampung merah-krem klasik andalan.",
        default_unlocked: true,
    },
    GearItemDef {
        id: "bobber_duck",
        category: GearCategory::Bobber,
        sprite_id: "bobber_duck",
        name_en: "Wooden Duck",
        name_id: "Bebek Kayu",
        desc_en: "Carved floating duckling bobber.",
        desc_id: "Pelampung ukiran bebek kayu lucu.",
        default_unlocked: false,
    },
    GearItemDef {
        id: "bobber_lotus",
        category: GearCategory::Bobber,
        sprite_id: "bobber_lotus",
        name_en: "Lotus Float",
        name_id: "Teratai Mini",
        desc_en: "Blooming lotus bud on tiny lilypad.",
        desc_id: "Kuncup teratai mekar di daun kecil.",
        default_unlocked: false,
    },
    GearItemDef {
        id: "bobber_lantern",
        category: GearCategory::Bobber,
        sprite_id: "bobber_lantern",
        name_en: "Lantern Float",
        name_id: "Lentera Air",
        desc_en: "Paper lantern float that glows at night!",
        desc_id: "Pelampung lentera menyala saat malam!",
        default_unlocked: false,
    },
    GearItemDef {
        id: "bobber_lily",
        category: GearCategory::Bobber,
        sprite_id: "bobber_lily",
        name_en: "River Lily Float",
        name_id: "Pelampung Lili",
        desc_en: "Riverbank Bundle reward: cream waterlily.",
        desc_id: "Hadiah Bundle Sungai: lili krem mekar.",
        default_unlocked: false,
    },
    GearItemDef {
        id: "bobber_shell",
        category: GearCategory::Bobber,
        sprite_id: "bobber_shell",
        name_en: "Coral Shell Float",
        name_id: "Pelampung Kerang",
        desc_en: "Coral Bundle reward: gleaming reef shell.",
        desc_id: "Hadiah Bundle Karang: kerang mutiara.",
        default_unlocked: false,
    },
    // --- Dock Decor Props (1 slot on wooden pier, rendered live!) ---
    GearItemDef {
        id: "decor_coffee",
        category: GearCategory::Decor,
        sprite_id: "decor_coffee",
        name_en: "Hot Coffee Mug",
        name_id: "Kopi Hangat",
        desc_en: "Steaming cozy mug resting on pier.",
        desc_id: "Gelas kopi hangat mengepul di dermaga.",
        default_unlocked: false,
    },
    GearItemDef {
        id: "decor_bonsai",
        category: GearCategory::Decor,
        sprite_id: "decor_bonsai",
        name_en: "Mini Bonsai",
        name_id: "Bonsai Mini",
        desc_en: "Lush cedar bonsai swaying on pier.",
        desc_id: "Bonsai mini rindang bergoyang pelan.",
        default_unlocked: false,
    },
    GearItemDef {
        id: "decor_windchime",
        category: GearCategory::Decor,
        sprite_id: "decor_windchime",
        name_en: "Wind Chime",
        name_id: "Lonceng Angin",
        desc_en: "Bamboo chime fluttering in river breeze.",
        desc_id: "Lonceng angin bambu berkibar lembut.",
        default_unlocked: false,
    },
    GearItemDef {
        id: "decor_teapot",
        category: GearCategory::Decor,
        sprite_id: "decor_teapot",
        name_en: "Zen Teapot",
        name_id: "Teko Zen",
        desc_en: "Bamboo Bundle reward: warm jade teapot.",
        desc_id: "Hadiah Bundle Bambu: teko giok hangat.",
        default_unlocked: false,
    },
    GearItemDef {
        id: "decor_maple_lamp",
        category: GearCategory::Decor,
        sprite_id: "decor_maple_lamp",
        name_en: "Maple Lantern",
        name_id: "Lentera Maple",
        desc_en: "Maple Bundle reward: glowing autumn lamp!",
        desc_id: "Hadiah Bundle Maple: lentera gugur hangat!",
        default_unlocked: false,
    },
    GearItemDef {
        id: "decor_yuzu_tub",
        category: GearCategory::Decor,
        sprite_id: "decor_yuzu_tub",
        name_en: "Yuzu Tub",
        name_id: "Bak Yuzu",
        desc_en: "Frostpine Bundle reward: steaming golden yuzu!",
        desc_id: "Hadiah Bundle Salju: bak yuzu hangat beruap!",
        default_unlocked: false,
    },
];

pub const CRAFT_RECIPES: &[CraftRecipeDef] = &[
    // --- [BAIT] Coin-saving specialty baits ---
    CraftRecipeDef {
        id: "rcp_bait_moss",
        category: CraftCategory::Bait,
        sprite_id: "bait_moss",
        name_en: "Moss Crumb x3",
        name_id: "Lumut x3",
        desc_en: "-15% wait, +20% weight. Craft 3 packs.",
        desc_id: "-15% waktu, +20% berat. Dapat 3.",
        ingredients: &[("mat_river_moss", 2), ("mat_driftwood", 1)],
        output: CraftOutput::Bait {
            bait_id: "bait_moss",
            qty: 3,
        },
    },
    CraftRecipeDef {
        id: "rcp_bait_firefly",
        category: CraftCategory::Bait,
        sprite_id: "bait_firefly",
        name_en: "Firefly Bait x2",
        name_id: "Kunang x2",
        desc_en: "+25% Luck, boosts Night/Rare anytime.",
        desc_id: "+25% Hoki, tarik ikan malam/langka.",
        ingredients: &[("mat_glow_pebble", 2), ("mat_river_moss", 1)],
        output: CraftOutput::Bait {
            bait_id: "bait_firefly",
            qty: 2,
        },
    },
    CraftRecipeDef {
        id: "rcp_bait_star",
        category: CraftCategory::Bait,
        sprite_id: "bait_star",
        name_en: "Star Bait x1",
        name_id: "Umpan Bintang x1",
        desc_en: "+35% Luck for Rare & Mythic catches!",
        desc_id: "+35% Hoki untuk ikan Rare & Mythic!",
        ingredients: &[("mat_river_pearl", 1), ("mat_glow_pebble", 1)],
        output: CraftOutput::Bait {
            bait_id: "bait_star",
            qty: 1,
        },
    },
    // --- [CHARM] Permanent passive trinkets ---
    CraftRecipeDef {
        id: "rcp_charm_frog_bell",
        category: CraftCategory::Charm,
        sprite_id: "charm_frog_bell",
        name_en: "Frog Bell",
        name_id: "Lonceng Kodok",
        desc_en: "Si Kodock +35% faster & 4x Blessing!",
        desc_id: "Si Kodock +35% rajin & Berkah 4x!",
        ingredients: &[("mat_driftwood", 2), ("mat_glow_pebble", 2)],
        output: CraftOutput::Gear {
            gear_id: "charm_frog_bell",
        },
    },
    CraftRecipeDef {
        id: "rcp_charm_raindrop",
        category: CraftCategory::Charm,
        sprite_id: "charm_raindrop",
        name_en: "Raindrop Charm",
        name_id: "Jimat Hujan",
        desc_en: "+12% Luck & +15% speed in Rain/Mist.",
        desc_id: "+12% Hoki & +15% cepat Hujan/Kabut.",
        ingredients: &[("mat_river_moss", 3), ("mat_river_pearl", 1)],
        output: CraftOutput::Gear {
            gear_id: "charm_raindrop",
        },
    },
    CraftRecipeDef {
        id: "rcp_charm_golden_lure",
        category: CraftCategory::Charm,
        sprite_id: "charm_golden_lure",
        name_en: "Golden Lure",
        name_id: "Umpan Emas",
        desc_en: "+10% fish weight (more 2* & 3*!).",
        desc_id: "+10% berat ikan (sering 2* & 3*!).",
        ingredients: &[("mat_golden_scale", 2), ("mat_river_pearl", 1)],
        output: CraftOutput::Gear {
            gear_id: "charm_golden_lure",
        },
    },
    // --- [STYLE] Hats, Bobbers, and Dock Decor ---
    CraftRecipeDef {
        id: "rcp_hat_rainhood",
        category: CraftCategory::Style,
        sprite_id: "hat_rainhood",
        name_en: "Raincoat Hood",
        name_id: "Topi Hujan",
        desc_en: "Golden sou'wester hat on your Angler.",
        desc_id: "Topi hujan emas dipakai langsung.",
        ingredients: &[("mat_river_moss", 2), ("mat_driftwood", 2)],
        output: CraftOutput::Gear {
            gear_id: "hat_rainhood",
        },
    },
    CraftRecipeDef {
        id: "rcp_hat_bamboo",
        category: CraftCategory::Style,
        sprite_id: "hat_bamboo",
        name_en: "Bamboo Caping",
        name_id: "Caping Bambu",
        desc_en: "Wide woven bamboo hat for your Angler.",
        desc_id: "Caping bambu klasik untuk pemancing.",
        ingredients: &[("mat_driftwood", 3), ("mat_river_pearl", 1)],
        output: CraftOutput::Gear {
            gear_id: "hat_bamboo",
        },
    },
    CraftRecipeDef {
        id: "rcp_hat_beanie",
        category: CraftCategory::Style,
        sprite_id: "hat_beanie",
        name_en: "Cozy Beanie",
        name_id: "Kupluk Rajut",
        desc_en: "Coral knit beanie with cream pom-pom.",
        desc_id: "Kupluk rajut hangat berpom-pom.",
        ingredients: &[("mat_glow_pebble", 2), ("mat_river_moss", 2)],
        output: CraftOutput::Gear {
            gear_id: "hat_beanie",
        },
    },
    CraftRecipeDef {
        id: "rcp_bobber_duck",
        category: CraftCategory::Style,
        sprite_id: "bobber_duck",
        name_en: "Wooden Duck",
        name_id: "Bebek Kayu",
        desc_en: "Cute carved wooden duckling bobber!",
        desc_id: "Pelampung bebek kayu lucu di air!",
        ingredients: &[("mat_driftwood", 3)],
        output: CraftOutput::Gear {
            gear_id: "bobber_duck",
        },
    },
    CraftRecipeDef {
        id: "rcp_bobber_lotus",
        category: CraftCategory::Style,
        sprite_id: "bobber_lotus",
        name_en: "Lotus Float",
        name_id: "Teratai Mini",
        desc_en: "Blooming lotus bobber on lilypad.",
        desc_id: "Pelampung bunga teratai mekar.",
        ingredients: &[("mat_river_moss", 2), ("mat_river_pearl", 1)],
        output: CraftOutput::Gear {
            gear_id: "bobber_lotus",
        },
    },
    CraftRecipeDef {
        id: "rcp_bobber_lantern",
        category: CraftCategory::Style,
        sprite_id: "bobber_lantern",
        name_en: "Lantern Float",
        name_id: "Lentera Air",
        desc_en: "Glowing floating paper lantern bobber!",
        desc_id: "Pelampung lentera menyala di malam!",
        ingredients: &[("mat_glow_pebble", 2), ("mat_golden_scale", 1)],
        output: CraftOutput::Gear {
            gear_id: "bobber_lantern",
        },
    },
    CraftRecipeDef {
        id: "rcp_decor_coffee",
        category: CraftCategory::Style,
        sprite_id: "decor_coffee",
        name_en: "Hot Coffee Mug",
        name_id: "Kopi Hangat",
        desc_en: "Steaming coffee mug placed on dock.",
        desc_id: "Gelas kopi mengepul di dermaga.",
        ingredients: &[("mat_driftwood", 2), ("mat_glow_pebble", 1)],
        output: CraftOutput::Gear {
            gear_id: "decor_coffee",
        },
    },
    CraftRecipeDef {
        id: "rcp_decor_bonsai",
        category: CraftCategory::Style,
        sprite_id: "decor_bonsai",
        name_en: "Mini Bonsai",
        name_id: "Bonsai Mini",
        desc_en: "Swaying mini cedar bonsai on dock.",
        desc_id: "Bonsai mini rindang di atas dermaga.",
        ingredients: &[("mat_river_moss", 3), ("mat_driftwood", 2)],
        output: CraftOutput::Gear {
            gear_id: "decor_bonsai",
        },
    },
    CraftRecipeDef {
        id: "rcp_decor_windchime",
        category: CraftCategory::Style,
        sprite_id: "decor_windchime",
        name_en: "Wind Chime",
        name_id: "Lonceng Angin",
        desc_en: "Bamboo chime fluttering on dock.",
        desc_id: "Lonceng angin bambu di dermaga.",
        ingredients: &[("mat_driftwood", 2), ("mat_river_pearl", 1)],
        output: CraftOutput::Gear {
            gear_id: "decor_windchime",
        },
    },
    // --- Feature 16 Craftable Angler Wardrobe Outfits ---
    CraftRecipeDef {
        id: "rcp_outer_raincoat",
        category: CraftCategory::Style,
        sprite_id: "outer_raincoat",
        name_en: "Rain Slicker",
        name_id: "Jas Hujan Emas",
        desc_en: "Bright amber raincoat built for drizzle!",
        desc_id: "Jas hujan kuning emas anti gerimis!",
        ingredients: &[("mat_river_moss", 2), ("mat_glow_pebble", 2)],
        output: CraftOutput::Gear {
            gear_id: "outer_raincoat",
        },
    },
    CraftRecipeDef {
        id: "rcp_outer_haori",
        category: CraftCategory::Style,
        sprite_id: "outer_haori",
        name_en: "Bamboo Haori",
        name_id: "Haori Bambu",
        desc_en: "Pine & sage robe jacket with cream trim.",
        desc_id: "Jaket haori hijau bambu berlis krem.",
        ingredients: &[("mat_driftwood", 3), ("mat_river_pearl", 1)],
        output: CraftOutput::Gear {
            gear_id: "outer_haori",
        },
    },
    CraftRecipeDef {
        id: "rcp_shirt_navy",
        category: CraftCategory::Style,
        sprite_id: "shirt_navy",
        name_en: "Night Flannel",
        name_id: "Flanel Malam",
        desc_en: "Deep river-navy flannel for starlit focus.",
        desc_id: "Flanel biru gelap hangat buat malam.",
        ingredients: &[("mat_glow_pebble", 2), ("mat_river_moss", 1)],
        output: CraftOutput::Gear {
            gear_id: "shirt_navy",
        },
    },
    CraftRecipeDef {
        id: "rcp_scarf_pearl",
        category: CraftCategory::Style,
        sprite_id: "scarf_pearl",
        name_en: "Pearl Ribbon",
        name_id: "Pita Mutiara",
        desc_en: "Flowing cream ribbon with pearl clasp.",
        desc_id: "Pita krem lembut berhias mutiara.",
        ingredients: &[("mat_river_pearl", 1), ("mat_driftwood", 2)],
        output: CraftOutput::Gear {
            gear_id: "scarf_pearl",
        },
    },
    CraftRecipeDef {
        id: "rcp_pants_slate",
        category: CraftCategory::Style,
        sprite_id: "pants_slate",
        name_en: "Night Slacks",
        name_id: "Celana Malam",
        desc_en: "Sleek deep-slate twilight trousers.",
        desc_id: "Celana gelap rapi untuk suasana malam.",
        ingredients: &[("mat_glow_pebble", 2), ("mat_driftwood", 2)],
        output: CraftOutput::Gear {
            gear_id: "pants_slate",
        },
    },
    CraftRecipeDef {
        id: "rcp_boots_moss",
        category: CraftCategory::Style,
        sprite_id: "boots_moss",
        name_en: "Swamp Wellies",
        name_id: "Boots Rawa",
        desc_en: "Deep pine-green muddy bank boots.",
        desc_id: "Boots hijau lumut kuat di tepi sungai.",
        ingredients: &[("mat_river_moss", 2), ("mat_driftwood", 1)],
        output: CraftOutput::Gear {
            gear_id: "boots_moss",
        },
    },
];

pub fn find_material(id: &str) -> Option<&'static MaterialDef> {
    MATERIALS.iter().find(|m| m.id == id)
}

pub fn find_gear(id: &str) -> Option<&'static GearItemDef> {
    GEAR_ITEMS.iter().find(|g| g.id == id)
}

pub fn find_recipe(id: &str) -> Option<&'static CraftRecipeDef> {
    CRAFT_RECIPES.iter().find(|r| r.id == id)
}

pub fn recipes_for_category(cat: CraftCategory) -> Vec<&'static CraftRecipeDef> {
    CRAFT_RECIPES
        .iter()
        .filter(|r| r.category == cat)
        .collect()
}

pub fn default_unlocked_gear() -> Vec<String> {
    GEAR_ITEMS
        .iter()
        .filter(|g| g.default_unlocked)
        .map(|g| g.id.to_string())
        .collect()
}

/// Passive bonus material roll on fish catch (NEVER replaces the fish catch!).
pub fn roll_catch_material_drop(
    weather: WeatherKind,
    tod: TimeOfDay,
    grade: u8,
    rarity: &str,
    frenzy_active: bool,
    rng: &mut fastrand::Rng,
) -> Option<(&'static str, u32)> {
    let drop_chance: f64 = if frenzy_active || grade >= 3 || rarity == "Rare" || rarity == "Mythic"
    {
        0.72
    } else if grade >= 2 {
        0.58
    } else {
        0.44
    };
    if rng.f64() > drop_chance {
        return None;
    }

    let mut w_drift = 34u32;
    let mut w_moss = 28u32;
    let mut w_pebble = 16u32;
    let mut w_pearl = 10u32;
    let mut w_scale = 6u32;

    if matches!(weather, WeatherKind::Breezy | WeatherKind::CozyRain) {
        w_moss += 24;
    }
    if matches!(tod, TimeOfDay::Evening | TimeOfDay::Night) || weather == WeatherKind::Misty {
        w_pebble += 24;
    }
    if grade >= 2 {
        w_pearl += 18;
    }
    if grade >= 3 {
        w_pearl += 16;
        w_scale += 14;
    }
    if rarity == "Rare" || rarity == "Mythic" || frenzy_active {
        w_scale += 26;
    }
    if weather == WeatherKind::Sunny && tod == TimeOfDay::Day {
        w_drift += 12;
    }

    let table: [(&str, u32); 5] = [
        ("mat_driftwood", w_drift),
        ("mat_river_moss", w_moss),
        ("mat_glow_pebble", w_pebble),
        ("mat_river_pearl", w_pearl),
        ("mat_golden_scale", w_scale),
    ];
    let total: u32 = table.iter().map(|(_, w)| *w).sum();
    let mut pick = rng.u32(0..total.max(1));
    for (id, w) in table {
        if pick < w {
            return Some((id, 1));
        }
        pick -= w;
    }
    Some(("mat_driftwood", 1))
}

/// Guaranteed cozy bonus material drop when completing a focus session!
pub fn roll_focus_material_drop(rng: &mut fastrand::Rng) -> (&'static str, u32) {
    let pool = [
        "mat_driftwood",
        "mat_river_moss",
        "mat_glow_pebble",
        "mat_river_pearl",
    ];
    let id = pool[rng.usize(0..pool.len())];
    let qty = if id == "mat_river_pearl" { 1 } else { 2 };
    (id, qty)
}
