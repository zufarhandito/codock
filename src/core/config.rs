use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const EMBEDDED_DEFAULT_CONFIG: &str = include_str!("../../data/game_config.json");

fn default_item_biome_id() -> String {
    "cozy_riverbank".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemDef {
    pub id: String,
    pub sprite_id: String,
    pub name_en: String,
    pub name_id: String,
    pub rarity: String,
    pub base_weight: f64,
    pub base_price: u32,
    pub min_weight_g: u32,
    pub max_weight_g: u32,
    pub is_fish: bool,
    pub time_bonus: String,
    #[serde(default = "default_item_biome_id")]
    pub biome_id: String,
}

impl ItemDef {
    pub fn matches_biome(&self, biome_id: &str) -> bool {
        self.biome_id == biome_id || self.biome_id == "any"
    }
}

fn default_rod_sprite_id() -> String {
    "rod_twig".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RodUpgradeDef {
    pub level: u8,
    #[serde(default = "default_rod_sprite_id")]
    pub sprite_id: String,
    pub name_en: String,
    pub name_id: String,
    pub cost: u32,
    pub speed_multiplier: f64,
    pub base_luck: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BasketUpgradeDef {
    pub level: u8,
    pub name_en: String,
    pub name_id: String,
    pub cost: u32,
    pub capacity: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoatUpgradeDef {
    pub level: u8,
    pub sprite_id: String,
    pub name_en: String,
    pub name_id: String,
    pub cost: u32,
    pub speed_multiplier: f64,
    pub base_luck: f64,
    pub weight_bonus: f64,
}

fn default_moss_price() -> u32 {
    12
}
fn default_moss_qty() -> u32 {
    3
}
fn default_moss_speed_reduction() -> f64 {
    0.15
}
fn default_moss_weight_bonus() -> f64 {
    0.20
}
fn default_firefly_price() -> u32 {
    25
}
fn default_firefly_qty() -> u32 {
    2
}
fn default_firefly_luck_bonus() -> f64 {
    0.25
}

fn default_boat_upgrades() -> Vec<BoatUpgradeDef> {
    vec![
        BoatUpgradeDef {
            level: 1,
            sprite_id: "boat_starter_bob".to_string(),
            name_en: "Starter Skiff Lv.1".to_string(),
            name_id: "Perahu Awal Lv.1".to_string(),
            cost: 0,
            speed_multiplier: 1.0,
            base_luck: 0.0,
            weight_bonus: 0.0,
        },
        BoatUpgradeDef {
            level: 2,
            sprite_id: "boat_cedar_bob".to_string(),
            name_en: "Cedar Skiff Lv.2".to_string(),
            name_id: "Perahu Cedar Lv.2".to_string(),
            cost: 350,
            speed_multiplier: 1.0,
            base_luck: 0.08,
            weight_bonus: 0.10,
        },
        BoatUpgradeDef {
            level: 3,
            sprite_id: "boat_lantern_bob".to_string(),
            name_en: "Lantern Sampan Lv.3".to_string(),
            name_id: "Sampan Lentera Lv.3".to_string(),
            cost: 750,
            speed_multiplier: 1.15,
            base_luck: 0.16,
            weight_bonus: 0.15,
        },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameConfig {
    pub version: u32,
    pub base_catch_interval_secs: f64,
    pub fast_demo_catch_interval_secs: f64,
    pub fast_demo_focus_secs: u32,
    pub fast_demo_break_secs: u32,
    pub session_completion_bonus_coins: u32,
    pub task_reward_coins: u32,
    pub daily_market_bonus_multiplier: f64,
    pub overflow_auto_sell_ratio: f64,
    pub bait_worm_pack_price: u32,
    pub bait_worm_pack_qty: u32,
    pub bait_worm_speed_reduction: f64,
    #[serde(default = "default_moss_price")]
    pub bait_moss_pack_price: u32,
    #[serde(default = "default_moss_qty")]
    pub bait_moss_pack_qty: u32,
    #[serde(default = "default_moss_speed_reduction")]
    pub bait_moss_speed_reduction: f64,
    #[serde(default = "default_moss_weight_bonus")]
    pub bait_moss_weight_bonus: f64,
    #[serde(default = "default_firefly_price")]
    pub bait_firefly_pack_price: u32,
    #[serde(default = "default_firefly_qty")]
    pub bait_firefly_pack_qty: u32,
    #[serde(default = "default_firefly_luck_bonus")]
    pub bait_firefly_luck_bonus: f64,
    pub bait_star_price: u32,
    pub bait_star_luck_bonus: f64,
    pub items: Vec<ItemDef>,
    pub rod_upgrades: Vec<RodUpgradeDef>,
    pub basket_upgrades: Vec<BasketUpgradeDef>,
    #[serde(default = "default_boat_upgrades")]
    pub boat_upgrades: Vec<BoatUpgradeDef>,
    pub bottle_quotes_en: Vec<String>,
    pub bottle_quotes_id: Vec<String>,
}

impl GameConfig {
    pub fn load(base_dir: &Path) -> Self {
        let candidate = base_dir.join("data").join("game_config.json");
        if let Ok(raw) = std::fs::read_to_string(&candidate) {
            if let Ok(cfg) = serde_json::from_str::<GameConfig>(&raw) {
                return cfg;
            }
        }
        Self::embedded_default()
    }

    pub fn embedded_default() -> Self {
        serde_json::from_str(EMBEDDED_DEFAULT_CONFIG)
            .expect("embedded data/game_config.json must be valid")
    }

    pub fn find_item(&self, id: &str) -> Option<&ItemDef> {
        self.items.iter().find(|it| it.id == id)
    }

    pub fn rod_for_level(&self, level: u8) -> &RodUpgradeDef {
        self.rod_upgrades
            .iter()
            .find(|r| r.level == level)
            .unwrap_or(&self.rod_upgrades[0])
    }

    pub fn next_rod(&self, level: u8) -> Option<&RodUpgradeDef> {
        self.rod_upgrades.iter().find(|r| r.level == level + 1)
    }

    pub fn basket_for_level(&self, level: u8) -> &BasketUpgradeDef {
        self.basket_upgrades
            .iter()
            .find(|b| b.level == level)
            .unwrap_or(&self.basket_upgrades[0])
    }

    pub fn next_basket(&self, level: u8) -> Option<&BasketUpgradeDef> {
        self.basket_upgrades.iter().find(|b| b.level == level + 1)
    }

    pub fn boat_for_level(&self, level: u8) -> &BoatUpgradeDef {
        self.boat_upgrades
            .iter()
            .find(|b| b.level == level)
            .unwrap_or(&self.boat_upgrades[0])
    }

    pub fn next_boat(&self, level: u8) -> Option<&BoatUpgradeDef> {
        self.boat_upgrades.iter().find(|b| b.level == level + 1)
    }

    pub fn fish_items(&self) -> Vec<&ItemDef> {
        self.items.iter().filter(|it| it.is_fish).collect()
    }

    pub fn items_for_biome(&self, biome_id: &str) -> Vec<&ItemDef> {
        self.items
            .iter()
            .filter(|it| it.matches_biome(biome_id))
            .collect()
    }

    pub fn fish_for_biome(&self, biome_id: &str) -> Vec<&ItemDef> {
        self.items
            .iter()
            .filter(|it| it.is_fish && it.biome_id == biome_id)
            .collect()
    }

    pub fn fish_for_unlocked_biomes(&self, unlocked_biomes: &[String]) -> Vec<&ItemDef> {
        self.items
            .iter()
            .filter(|it| {
                it.is_fish
                    && (it.biome_id == "any"
                        || unlocked_biomes.iter().any(|b| b == &it.biome_id))
            })
            .collect()
    }
}

/// Resolve project resource root (searching CWD, exe dir, and parent of target/release).
pub fn resolve_resource_root() -> PathBuf {
    if let Ok(cwd) = std::env::current_dir() {
        if cwd.join("assets").join("assets_manifest.json").exists() {
            return cwd;
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if dir.join("assets").join("assets_manifest.json").exists() {
                return dir.to_path_buf();
            }
            // Handle cargo run / target/release/codock.exe layout
            if let Some(p1) = dir.parent() {
                if p1.join("assets").join("assets_manifest.json").exists() {
                    return p1.to_path_buf();
                }
                if let Some(p2) = p1.parent() {
                    if p2.join("assets").join("assets_manifest.json").exists() {
                        return p2.to_path_buf();
                    }
                }
            }
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}
