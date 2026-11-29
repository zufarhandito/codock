//! Feature 16 — Modular Paper-Doll Wardrobe, Skin/Hair Customization & Outfit Boutique.
//! 100% pure cosmetics (zero stats, zero P2W) across 8 Angler slots:
//! Skin, Hair, Hat, Shirt, Outer/Vest, Scarf, Pants, and Boots.

use crate::core::i18n::Locale;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WardrobeSlot {
    Hat,
    Shirt,
    Outer,
    Scarf,
    Pants,
    Boots,
    Skin,
    Hair,
}

impl WardrobeSlot {
    pub fn short_label(self, locale: Locale) -> &'static str {
        match (self, locale) {
            (WardrobeSlot::Hat, Locale::En) => "HAT",
            (WardrobeSlot::Hat, Locale::Id) => "TOPI",
            (WardrobeSlot::Shirt, Locale::En) => "SHIRT",
            (WardrobeSlot::Shirt, Locale::Id) => "BAJU",
            (WardrobeSlot::Outer, Locale::En) => "OUTER",
            (WardrobeSlot::Outer, Locale::Id) => "ROMPI",
            (WardrobeSlot::Scarf, Locale::En) => "SCARF",
            (WardrobeSlot::Scarf, Locale::Id) => "SYAL",
            (WardrobeSlot::Pants, Locale::En) => "PANTS",
            (WardrobeSlot::Pants, Locale::Id) => "CELANA",
            (WardrobeSlot::Boots, Locale::En) => "BOOTS",
            (WardrobeSlot::Boots, Locale::Id) => "SEPATU",
            (WardrobeSlot::Skin, Locale::En) => "SKIN",
            (WardrobeSlot::Skin, Locale::Id) => "KULIT",
            (WardrobeSlot::Hair, Locale::En) => "HAIR",
            (WardrobeSlot::Hair, Locale::Id) => "RAMBUT",
        }
    }

    pub fn is_top_group(self) -> bool {
        matches!(self, WardrobeSlot::Shirt | WardrobeSlot::Outer | WardrobeSlot::Scarf)
    }

    pub fn is_bottom_group(self) -> bool {
        matches!(self, WardrobeSlot::Pants | WardrobeSlot::Boots)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutfitFilter {
    All,
    Hat,
    Top,
    Bottom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WardrobeSource {
    /// Free & unlocked from the very start (classic outfit, No Hat/Outer/Scarf, all Skin/Hair).
    Starter,
    /// Purchasable with Coins inside SHOP -> OUTFIT (Boutique).
    Shop(u32),
    /// Craftable with passive river materials inside BAG -> CRAFT -> STYLE.
    Craft,
    /// Exclusive stat-free reward unlocked via The Old Angler's Journal & Cozy Bundles.
    Journal,
}

#[derive(Debug, Clone, Copy)]
pub struct WardrobeItemDef {
    pub id: &'static str,
    pub slot: WardrobeSlot,
    pub name_en: &'static str,
    pub name_id: &'static str,
    pub desc_en: &'static str,
    pub desc_id: &'static str,
    pub source: WardrobeSource,
}

impl WardrobeItemDef {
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

    pub fn default_unlocked(&self) -> bool {
        matches!(self.source, WardrobeSource::Starter)
    }

    pub fn shop_price(&self) -> Option<u32> {
        match self.source {
            WardrobeSource::Shop(p) => Some(p),
            _ => None,
        }
    }
}

/// Complete live visual appearance of the Angler across Diorama, Promenade, and Wardrobe previews.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnglerAppearance {
    pub skin: String,
    pub hair: String,
    pub hat: String,
    pub shirt: String,
    pub outer: String,
    pub scarf: String,
    pub pants: String,
    pub boots: String,
}

impl Default for AnglerAppearance {
    fn default() -> Self {
        Self {
            skin: DEFAULT_SKIN.to_string(),
            hair: DEFAULT_HAIR.to_string(),
            hat: DEFAULT_HAT.to_string(),
            shirt: DEFAULT_SHIRT.to_string(),
            outer: DEFAULT_OUTER.to_string(),
            scarf: DEFAULT_SCARF.to_string(),
            pants: DEFAULT_PANTS.to_string(),
            boots: DEFAULT_BOOTS.to_string(),
        }
    }
}

impl AnglerAppearance {
    /// Returns a cloned appearance with a single item temporarily previewed (for Boutique Try-On!).
    pub fn with_preview(&self, item: &WardrobeItemDef) -> Self {
        let mut next = self.clone();
        match item.slot {
            WardrobeSlot::Skin => next.skin = item.id.to_string(),
            WardrobeSlot::Hair => next.hair = item.id.to_string(),
            WardrobeSlot::Hat => next.hat = item.id.to_string(),
            WardrobeSlot::Shirt => next.shirt = item.id.to_string(),
            WardrobeSlot::Outer => next.outer = item.id.to_string(),
            WardrobeSlot::Scarf => next.scarf = item.id.to_string(),
            WardrobeSlot::Pants => next.pants = item.id.to_string(),
            WardrobeSlot::Boots => next.boots = item.id.to_string(),
        }
        next
    }
}

pub const DEFAULT_SKIN: &str = "skin_peach";
pub const DEFAULT_HAIR: &str = "hair_bark";
pub const DEFAULT_HAT: &str = "hat_straw";
pub const DEFAULT_SHIRT: &str = "shirt_terracotta";
pub const DEFAULT_OUTER: &str = "outer_overalls";
pub const DEFAULT_SCARF: &str = "scarf_terracotta";
pub const DEFAULT_PANTS: &str = "pants_denim";
pub const DEFAULT_BOOTS: &str = "boots_cedar";

pub const WARDROBE_ITEMS: &[WardrobeItemDef] = &[
    // =========================================================================
    // 1. SKIN TONES (5 free starter tones, strictly Cozy Riverbank 24)
    // =========================================================================
    WardrobeItemDef {
        id: "skin_peach",
        slot: WardrobeSlot::Skin,
        name_en: "Warm Peach",
        name_id: "Sawo Cerah",
        desc_en: "Classic warm peach riverbank tone.",
        desc_id: "Warna kulit cerah hangat klasik.",
        source: WardrobeSource::Starter,
    },
    WardrobeItemDef {
        id: "skin_cream",
        slot: WardrobeSlot::Skin,
        name_en: "Fair Cream",
        name_id: "Putih Hangat",
        desc_en: "Soft cream tone with rosy cheeks.",
        desc_id: "Kulit cerah lembut bersemu hangat.",
        source: WardrobeSource::Starter,
    },
    WardrobeItemDef {
        id: "skin_sand",
        slot: WardrobeSlot::Skin,
        name_en: "Sunlit Sand",
        name_id: "Kuning Langsat",
        desc_en: "Golden sunlit tone by the river.",
        desc_id: "Kuning langsat hangat bermentari.",
        source: WardrobeSource::Starter,
    },
    WardrobeItemDef {
        id: "skin_oak",
        slot: WardrobeSlot::Skin,
        name_en: "Honey Bronze",
        name_id: "Sawo Matang",
        desc_en: "Rich warm bronze tanned by sun.",
        desc_id: "Sawo matang sehat khas pemancing.",
        source: WardrobeSource::Starter,
    },
    WardrobeItemDef {
        id: "skin_cedar",
        slot: WardrobeSlot::Skin,
        name_en: "Deep Cedar",
        name_id: "Coklat Manis",
        desc_en: "Deep warm cocoa-cedar complexion.",
        desc_id: "Kulit coklat hangat yang manis.",
        source: WardrobeSource::Starter,
    },
    // =========================================================================
    // 2. HAIR COLORS (5 free starter colors, visible under hats & bare head)
    // =========================================================================
    WardrobeItemDef {
        id: "hair_bark",
        slot: WardrobeSlot::Hair,
        name_en: "Chestnut Bark",
        name_id: "Coklat Tua",
        desc_en: "Classic cozy dark chestnut hair.",
        desc_id: "Rambut coklat tua klasik yang rapi.",
        source: WardrobeSource::Starter,
    },
    WardrobeItemDef {
        id: "hair_ink",
        slot: WardrobeSlot::Hair,
        name_en: "Midnight Raven",
        name_id: "Hitam Legam",
        desc_en: "Deep slate-black hair with sheen.",
        desc_id: "Rambut hitam pekat berkilau lembut.",
        source: WardrobeSource::Starter,
    },
    WardrobeItemDef {
        id: "hair_honey",
        slot: WardrobeSlot::Hair,
        name_en: "Honey Blonde",
        name_id: "Pirang Madu",
        desc_en: "Warm golden-amber sunlit hair.",
        desc_id: "Rambut pirang madu hangat keemasan.",
        source: WardrobeSource::Starter,
    },
    WardrobeItemDef {
        id: "hair_terracotta",
        slot: WardrobeSlot::Hair,
        name_en: "Autumn Ginger",
        name_id: "Merah Senja",
        desc_en: "Warm terracotta-coral autumn hair.",
        desc_id: "Rambut merah senja hangat ceria.",
        source: WardrobeSource::Starter,
    },
    WardrobeItemDef {
        id: "hair_silver",
        slot: WardrobeSlot::Hair,
        name_en: "Silver Mist",
        name_id: "Perak Kabut",
        desc_en: "Calm silver-mist hair like fog.",
        desc_id: "Rambut perak sejuk bak kabut pagi.",
        source: WardrobeSource::Starter,
    },
    // =========================================================================
    // 3. HATS (7 styles: Default Bucket, Bare Hair, 2 Shop, 3 Craft)
    // =========================================================================
    WardrobeItemDef {
        id: "hat_straw",
        slot: WardrobeSlot::Hat,
        name_en: "Bucket Hat",
        name_id: "Topi Kanvas",
        desc_en: "Classic cream angler bucket hat.",
        desc_id: "Topi klasik pemancing yang nyaman.",
        source: WardrobeSource::Starter,
    },
    WardrobeItemDef {
        id: "hat_none",
        slot: WardrobeSlot::Hat,
        name_en: "No Hat (Hair)",
        name_id: "Tanpa Topi",
        desc_en: "Go hat-free & show your hairstyle!",
        desc_id: "Lepas topi agar rambutmu tampil!",
        source: WardrobeSource::Starter,
    },
    WardrobeItemDef {
        id: "hat_cap",
        slot: WardrobeSlot::Hat,
        name_en: "River Cap",
        name_id: "Topi Pancing",
        desc_en: "Crisp pine & sage brimmed cap.",
        desc_id: "Topi pet hijau pinus sporty.",
        source: WardrobeSource::Shop(65),
    },
    WardrobeItemDef {
        id: "hat_sunhat",
        slot: WardrobeSlot::Hat,
        name_en: "Sun Straw Hat",
        name_id: "Topi Pantai",
        desc_en: "Wide straw hat with coral band.",
        desc_id: "Topi jerami lebar berpita koral.",
        source: WardrobeSource::Shop(85),
    },
    WardrobeItemDef {
        id: "hat_rainhood",
        slot: WardrobeSlot::Hat,
        name_en: "Raincoat Hood",
        name_id: "Topi Hujan",
        desc_en: "Warm golden hat for cozy rain.",
        desc_id: "Topi hujan emas anti gerimis.",
        source: WardrobeSource::Craft,
    },
    WardrobeItemDef {
        id: "hat_bamboo",
        slot: WardrobeSlot::Hat,
        name_en: "Bamboo Caping",
        name_id: "Caping Bambu",
        desc_en: "Woven bamboo hat for sunlit days.",
        desc_id: "Caping bambu anyaman teduh.",
        source: WardrobeSource::Craft,
    },
    WardrobeItemDef {
        id: "hat_beanie",
        slot: WardrobeSlot::Hat,
        name_en: "Cozy Beanie",
        name_id: "Kupluk Rajut",
        desc_en: "Snug coral knit beanie with pom.",
        desc_id: "Kupluk rajut hangat berpom-pom.",
        source: WardrobeSource::Craft,
    },
    WardrobeItemDef {
        id: "hat_keeper_crown",
        slot: WardrobeSlot::Hat,
        name_en: "Keeper Crown",
        name_id: "Mahkota Penjaga",
        desc_en: "Story Finale reward: golden laurel hat.",
        desc_id: "Hadiah Tamat: topi mahkota emas kakek.",
        source: WardrobeSource::Journal,
    },
    // =========================================================================
    // 4. SHIRTS & SLEEVES (6 styles: 1 Starter, 4 Shop, 1 Craft)
    // =========================================================================
    WardrobeItemDef {
        id: "shirt_terracotta",
        slot: WardrobeSlot::Shirt,
        name_en: "Terracotta Tee",
        name_id: "Kaos Terrakota",
        desc_en: "Warm clay-orange long-sleeve tee.",
        desc_id: "Kaos lengan panjang terrakota.",
        source: WardrobeSource::Starter,
    },
    WardrobeItemDef {
        id: "shirt_cream",
        slot: WardrobeSlot::Shirt,
        name_en: "Cream Linen",
        name_id: "Kemeja Linen",
        desc_en: "Breezy cream linen for sunny days.",
        desc_id: "Kemeja linen krem adem siang hari.",
        source: WardrobeSource::Shop(55),
    },
    WardrobeItemDef {
        id: "shirt_sage",
        slot: WardrobeSlot::Shirt,
        name_en: "Sage Sweater",
        name_id: "Sweter Lumut",
        desc_en: "Soft mossy-sage knit sweater.",
        desc_id: "Sweter rajut hijau sage nyaman.",
        source: WardrobeSource::Shop(75),
    },
    WardrobeItemDef {
        id: "shirt_sailor",
        slot: WardrobeSlot::Shirt,
        name_en: "Sailor Stripes",
        name_id: "Kaos Pelaut",
        desc_en: "Crisp cream & navy striped tee.",
        desc_id: "Kaos garis krem-biru ala pelaut.",
        source: WardrobeSource::Shop(95),
    },
    WardrobeItemDef {
        id: "shirt_berry",
        slot: WardrobeSlot::Shirt,
        name_en: "Berry Pullover",
        name_id: "Rajut Berry",
        desc_en: "Plush rose-berry autumn knit top.",
        desc_id: "Atasan rajut berry hangat lembut.",
        source: WardrobeSource::Shop(110),
    },
    WardrobeItemDef {
        id: "shirt_navy",
        slot: WardrobeSlot::Shirt,
        name_en: "Night Flannel",
        name_id: "Flanel Malam",
        desc_en: "Deep navy flannel for night focus.",
        desc_id: "Flanel biru gelap hangat malam.",
        source: WardrobeSource::Craft,
    },
    // =========================================================================
    // 5. OUTERS & VESTS (6 styles: 2 Starter incl. None, 2 Shop, 2 Craft)
    // =========================================================================
    WardrobeItemDef {
        id: "outer_overalls",
        slot: WardrobeSlot::Outer,
        name_en: "Denim Overalls",
        name_id: "Overall Denim",
        desc_en: "Cozy denim bib with brass pin.",
        desc_id: "Overall denim berkancing emas.",
        source: WardrobeSource::Starter,
    },
    WardrobeItemDef {
        id: "outer_none",
        slot: WardrobeSlot::Outer,
        name_en: "No Outer",
        name_id: "Tanpa Rompi",
        desc_en: "Hide outer layer to show shirt!",
        desc_id: "Lepas luaran agar baju terlihat!",
        source: WardrobeSource::Starter,
    },
    WardrobeItemDef {
        id: "outer_vest",
        slot: WardrobeSlot::Outer,
        name_en: "Angler Vest",
        name_id: "Rompi Pancing",
        desc_en: "Warm khaki vest with pockets.",
        desc_id: "Rompi pancing khaki banyak saku.",
        source: WardrobeSource::Shop(120),
    },
    WardrobeItemDef {
        id: "outer_cardigan",
        slot: WardrobeSlot::Outer,
        name_en: "Cozy Cardigan",
        name_id: "Kardigan Rajut",
        desc_en: "Berry cardigan with cream buttons.",
        desc_id: "Kardigan berry berkancing krem.",
        source: WardrobeSource::Shop(145),
    },
    WardrobeItemDef {
        id: "outer_raincoat",
        slot: WardrobeSlot::Outer,
        name_en: "Rain Slicker",
        name_id: "Jas Hujan Emas",
        desc_en: "Bright amber coat built for rain!",
        desc_id: "Jas hujan kuning emas anti hujan!",
        source: WardrobeSource::Craft,
    },
    WardrobeItemDef {
        id: "outer_haori",
        slot: WardrobeSlot::Outer,
        name_en: "Bamboo Haori",
        name_id: "Haori Bambu",
        desc_en: "Pine & sage haori with cream trim.",
        desc_id: "Jaket haori hijau bambu berlis krem.",
        source: WardrobeSource::Craft,
    },
    WardrobeItemDef {
        id: "outer_heritage",
        slot: WardrobeSlot::Outer,
        name_en: "Grandpa Coat",
        name_id: "Mantel Kakek",
        desc_en: "All 4 Bundles reward: golden-trim coat.",
        desc_id: "Hadiah 4 Bundle: mantel warisan kakek.",
        source: WardrobeSource::Journal,
    },
    // =========================================================================
    // 6. SCARVES & NECKWEAR (5 styles: 2 Starter incl. None, 2 Shop, 1 Craft)
    // =========================================================================
    WardrobeItemDef {
        id: "scarf_terracotta",
        slot: WardrobeSlot::Scarf,
        name_en: "Cozy Scarf",
        name_id: "Syal Terrakota",
        desc_en: "Fluttering terracotta wool scarf.",
        desc_id: "Syal wol terrakota berkibar santai.",
        source: WardrobeSource::Starter,
    },
    WardrobeItemDef {
        id: "scarf_none",
        slot: WardrobeSlot::Scarf,
        name_en: "No Scarf",
        name_id: "Tanpa Syal",
        desc_en: "Breezy open neckline without scarf.",
        desc_id: "Tanpa syal, leher santai dan lega.",
        source: WardrobeSource::Starter,
    },
    WardrobeItemDef {
        id: "scarf_moss",
        slot: WardrobeSlot::Scarf,
        name_en: "Forest Scarf",
        name_id: "Syal Lumut",
        desc_en: "Lush sage & pine knit wool scarf.",
        desc_id: "Syal rajut hijau hutan yang adem.",
        source: WardrobeSource::Shop(65),
    },
    WardrobeItemDef {
        id: "scarf_amber",
        slot: WardrobeSlot::Scarf,
        name_en: "Sun Bandana",
        name_id: "Bandana Senja",
        desc_en: "Bright honey-amber neckerchief.",
        desc_id: "Bandana kuning emas cerah bergaya.",
        source: WardrobeSource::Shop(85),
    },
    WardrobeItemDef {
        id: "scarf_pearl",
        slot: WardrobeSlot::Scarf,
        name_en: "Pearl Ribbon",
        name_id: "Pita Mutiara",
        desc_en: "Cream ribbon with pearl clasp.",
        desc_id: "Pita krem berhias kancing mutiara.",
        source: WardrobeSource::Craft,
    },
    // =========================================================================
    // 7. PANTS & BOTTOMS (5 styles: 1 Starter, 3 Shop, 1 Craft)
    // =========================================================================
    WardrobeItemDef {
        id: "pants_denim",
        slot: WardrobeSlot::Pants,
        name_en: "Cozy Denim",
        name_id: "Celana Denim",
        desc_en: "Trusty riverbank denim pants.",
        desc_id: "Celana denim biru nyaman dipakai.",
        source: WardrobeSource::Starter,
    },
    WardrobeItemDef {
        id: "pants_cargo",
        slot: WardrobeSlot::Pants,
        name_en: "Moss Cargo",
        name_id: "Cargo Hijau",
        desc_en: "Sturdy pine-moss cargo pants.",
        desc_id: "Cargo hijau lumut siap petualang.",
        source: WardrobeSource::Shop(70),
    },
    WardrobeItemDef {
        id: "pants_khaki",
        slot: WardrobeSlot::Pants,
        name_en: "Sand Khaki",
        name_id: "Celana Khaki",
        desc_en: "Clean sand & oak tailored chinos.",
        desc_id: "Celana khaki pasir rapi & santai.",
        source: WardrobeSource::Shop(80),
    },
    WardrobeItemDef {
        id: "pants_shorts",
        slot: WardrobeSlot::Pants,
        name_en: "Beach Shorts",
        name_id: "Celana Pendek",
        desc_en: "Coral shorts for warm cove days!",
        desc_id: "Celana pendek koral santai pantai!",
        source: WardrobeSource::Shop(95),
    },
    WardrobeItemDef {
        id: "pants_slate",
        slot: WardrobeSlot::Pants,
        name_en: "Night Slacks",
        name_id: "Celana Malam",
        desc_en: "Sleek deep-slate twilight pants.",
        desc_id: "Celana gelap rapi untuk malam.",
        source: WardrobeSource::Craft,
    },
    // =========================================================================
    // 8. BOOTS & FOOTWEAR (5 styles: 1 Starter, 3 Shop, 1 Craft)
    // =========================================================================
    WardrobeItemDef {
        id: "boots_cedar",
        slot: WardrobeSlot::Boots,
        name_en: "Leather Boots",
        name_id: "Boots Kulit",
        desc_en: "Warm cedar leather fishing boots.",
        desc_id: "Sepatu boots kulit coklat tangguh.",
        source: WardrobeSource::Starter,
    },
    WardrobeItemDef {
        id: "boots_rain",
        slot: WardrobeSlot::Boots,
        name_en: "Rain Boots",
        name_id: "Boots Hujan",
        desc_en: "Cheerful golden waterproof boots!",
        desc_id: "Boots karet kuning cerah anti air!",
        source: WardrobeSource::Shop(60),
    },
    WardrobeItemDef {
        id: "boots_sneaker",
        slot: WardrobeSlot::Boots,
        name_en: "Cream Kicks",
        name_id: "Sepatu Kanvas",
        desc_en: "Comfy cream canvas deck sneakers.",
        desc_id: "Sepatu kanvas krem kasual ringan.",
        source: WardrobeSource::Shop(75),
    },
    WardrobeItemDef {
        id: "boots_sandal",
        slot: WardrobeSlot::Boots,
        name_en: "Beach Sandals",
        name_id: "Sandal Pantai",
        desc_en: "Woven oak sandals for sandy coves.",
        desc_id: "Sandal tali kayu santai di teluk.",
        source: WardrobeSource::Shop(65),
    },
    WardrobeItemDef {
        id: "boots_moss",
        slot: WardrobeSlot::Boots,
        name_en: "Swamp Wellies",
        name_id: "Boots Rawa",
        desc_en: "Deep pine-green muddy bank boots.",
        desc_id: "Boots hijau lumut kuat di sungai.",
        source: WardrobeSource::Craft,
    },
];

pub fn find_item(id: &str) -> Option<&'static WardrobeItemDef> {
    WARDROBE_ITEMS.iter().find(|i| i.id == id)
}

pub fn shop_items(filter: OutfitFilter) -> Vec<&'static WardrobeItemDef> {
    WARDROBE_ITEMS
        .iter()
        .filter(|i| matches!(i.source, WardrobeSource::Shop(_)))
        .filter(|i| match filter {
            OutfitFilter::All => true,
            OutfitFilter::Hat => i.slot == WardrobeSlot::Hat,
            OutfitFilter::Top => i.slot.is_top_group(),
            OutfitFilter::Bottom => i.slot.is_bottom_group(),
        })
        .collect()
}

pub fn default_unlocked_wardrobe() -> Vec<String> {
    WARDROBE_ITEMS
        .iter()
        .filter(|i| i.default_unlocked())
        .map(|i| i.id.to_string())
        .collect()
}
