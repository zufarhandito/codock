use crate::core::config::GameConfig;
use crate::core::state::{BasketItem, SaveData};

/// Deterministic hash of `YYYY-MM-DD` date string to select today's +30% featured fish
/// strictly from unlocked/owned biomes (never promoting fish from an unowned DLC biome).
pub fn daily_featured_fish_id_for_biomes(
    date_yyyy_mm_dd: &str,
    unlocked_biomes: &[String],
    cfg: &GameConfig,
) -> String {
    let fishes = cfg.fish_for_unlocked_biomes(unlocked_biomes);
    let fishes = if fishes.is_empty() {
        cfg.fish_items()
    } else {
        fishes
    };
    if fishes.is_empty() {
        return "fish_carp".to_string();
    }
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in date_yyyy_mm_dd.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    let idx = (hash as usize) % fishes.len();
    fishes[idx].id.clone()
}

/// Backward-compatible wrapper across all base fish.
#[allow(dead_code)]
pub fn daily_featured_fish_id(date_yyyy_mm_dd: &str, cfg: &GameConfig) -> String {
    let all = vec!["cozy_riverbank".to_string()];
    daily_featured_fish_id_for_biomes(date_yyyy_mm_dd, &all, cfg)
}

/// Trophy Star Grade price multiplier (`1* = 1.0x`, `2* = 1.25x`, `3* = 1.6x`).
pub fn grade_multiplier(grade: u8) -> f64 {
    match grade {
        3 => 1.6,
        2 => 1.25,
        _ => 1.0,
    }
}

/// Compute base sell price for an item, applying +30% bonus if it is today's featured fish.
pub fn sell_price_for_item(item_id: &str, featured_fish_id: &str, cfg: &GameConfig) -> u32 {
    let base = cfg.find_item(item_id).map(|i| i.base_price).unwrap_or(10);
    if item_id == featured_fish_id {
        ((base as f64) * cfg.daily_market_bonus_multiplier).round() as u32
    } else {
        base
    }
}

/// Compute Trophy-grade sell price, stacking grade multiplier on top of today's +30% bonus.
pub fn sell_price_with_grade(
    item_id: &str,
    grade: u8,
    featured_fish_id: &str,
    cfg: &GameConfig,
) -> u32 {
    let base = sell_price_for_item(item_id, featured_fish_id, cfg);
    ((base as f64) * grade_multiplier(grade)).round() as u32
}

/// Overflow auto-sell value when basket is full during focus (80% base value).
pub fn overflow_auto_sell_price(item_id: &str, cfg: &GameConfig) -> u32 {
    let base = cfg.find_item(item_id).map(|i| i.base_price).unwrap_or(10);
    (((base as f64) * cfg.overflow_auto_sell_ratio).round() as u32).max(1)
}

/// Overflow auto-sell value accounting for Trophy star grade.
pub fn overflow_auto_sell_price_with_grade(item_id: &str, grade: u8, cfg: &GameConfig) -> u32 {
    let base = overflow_auto_sell_price(item_id, cfg);
    (((base as f64) * grade_multiplier(grade)).round() as u32).max(1)
}

/// Sell a single unlocked item at index from basket; returns earned coins if sold.
pub fn sell_one(
    save: &mut SaveData,
    index: usize,
    featured_fish_id: &str,
    cfg: &GameConfig,
) -> Option<(BasketItem, u32)> {
    if index >= save.basket.len() || save.basket[index].locked {
        return None;
    }
    let item = save.basket.remove(index);
    let coins = sell_price_with_grade(&item.item_id, item.effective_grade(), featured_fish_id, cfg);
    save.coins = save.coins.saturating_add(coins);
    Some((item, coins))
}

/// Sell all UNLOCKED items currently in basket (safely preserving locked trophies!).
/// Returns (count_sold, total_coins).
pub fn sell_all(
    save: &mut SaveData,
    featured_fish_id: &str,
    cfg: &GameConfig,
) -> (usize, u32) {
    if save.basket.is_empty() {
        return (0, 0);
    }
    let mut kept = Vec::new();
    let mut sold_count = 0usize;
    let mut total = 0u32;
    for item in save.basket.drain(..) {
        if item.locked {
            kept.push(item);
        } else {
            sold_count += 1;
            total = total.saturating_add(sell_price_with_grade(
                &item.item_id,
                item.effective_grade(),
                featured_fish_id,
                cfg,
            ));
        }
    }
    save.basket = kept;
    save.coins = save.coins.saturating_add(total);
    (sold_count, total)
}

pub fn buy_worm_pack(save: &mut SaveData, cfg: &GameConfig) -> bool {
    if save.coins < cfg.bait_worm_pack_price {
        return false;
    }
    save.coins -= cfg.bait_worm_pack_price;
    *save.bait_counts.entry("bait_worm".to_string()).or_insert(0) += cfg.bait_worm_pack_qty;
    true
}

pub fn buy_moss_pack(save: &mut SaveData, cfg: &GameConfig) -> bool {
    if save.coins < cfg.bait_moss_pack_price {
        return false;
    }
    save.coins -= cfg.bait_moss_pack_price;
    *save.bait_counts.entry("bait_moss".to_string()).or_insert(0) += cfg.bait_moss_pack_qty;
    true
}

pub fn buy_firefly_pack(save: &mut SaveData, cfg: &GameConfig) -> bool {
    if save.coins < cfg.bait_firefly_pack_price {
        return false;
    }
    save.coins -= cfg.bait_firefly_pack_price;
    *save
        .bait_counts
        .entry("bait_firefly".to_string())
        .or_insert(0) += cfg.bait_firefly_pack_qty;
    true
}

pub fn buy_star_bait(save: &mut SaveData, cfg: &GameConfig) -> bool {
    if save.coins < cfg.bait_star_price {
        return false;
    }
    save.coins -= cfg.bait_star_price;
    *save.bait_counts.entry("bait_star".to_string()).or_insert(0) += 1;
    true
}

pub fn buy_next_rod(save: &mut SaveData, cfg: &GameConfig) -> bool {
    if let Some(next) = cfg.next_rod(save.rod_level) {
        if save.coins >= next.cost {
            save.coins -= next.cost;
            save.rod_level = next.level;
            return true;
        }
    }
    false
}

pub fn buy_next_basket(save: &mut SaveData, cfg: &GameConfig) -> bool {
    if let Some(next) = cfg.next_basket(save.basket_level) {
        if save.coins >= next.cost {
            save.coins -= next.cost;
            save.basket_level = next.level;
            return true;
        }
    }
    false
}

pub fn buy_next_boat(save: &mut SaveData, cfg: &GameConfig) -> bool {
    if let Some(next) = cfg.next_boat(save.boat_level) {
        if save.coins >= next.cost {
            save.coins -= next.cost;
            save.boat_level = next.level;
            return true;
        }
    }
    false
}

fn fnv1a_64(seed: &str) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in seed.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

/// Generate 3 deterministic Daily Fishing Orders for a given `YYYY-MM-DD` date,
/// restricted to fish species from unlocked/owned biomes.
pub fn generate_daily_orders_for_biomes(
    date_yyyy_mm_dd: &str,
    unlocked_biomes: &[String],
    cfg: &GameConfig,
) -> Vec<crate::core::state::DailyOrder> {
    use crate::core::state::{DailyOrder, DailyOrderKind};

    let h = fnv1a_64(&format!("codock_orders:{date_yyyy_mm_dd}"));
    let pool: Vec<&str> = cfg
        .fish_for_unlocked_biomes(unlocked_biomes)
        .into_iter()
        .filter(|it| it.rarity == "Common" || it.rarity == "Uncommon")
        .map(|it| it.id.as_str())
        .collect();
    let species_id = if pool.is_empty() {
        "fish_carp".to_string()
    } else {
        pool[(h as usize) % pool.len()].to_string()
    };
    let require_perfect = ((h >> 8) & 1) == 1;

    vec![
        DailyOrder {
            id: format!("ord_sp_{date_yyyy_mm_dd}"),
            kind: DailyOrderKind::CatchSpecies {
                item_id: species_id,
            },
            target: 2,
            progress: 0,
            reward_coins: 40,
            reward_bait_id: "bait_moss".to_string(),
            reward_bait_qty: 3,
            claimed: false,
        },
        DailyOrder {
            id: format!("ord_tr_{date_yyyy_mm_dd}"),
            kind: DailyOrderKind::CatchTrophyOrRare,
            target: 1,
            progress: 0,
            reward_coins: 55,
            reward_bait_id: "bait_firefly".to_string(),
            reward_bait_qty: 2,
            claimed: false,
        },
        DailyOrder {
            id: format!("ord_ac_{date_yyyy_mm_dd}"),
            kind: DailyOrderKind::CatchAnyOrHook { require_perfect },
            target: if require_perfect { 1 } else { 3 },
            progress: 0,
            reward_coins: 45,
            reward_bait_id: "bait_star".to_string(),
            reward_bait_qty: 1,
            claimed: false,
        },
    ]
}

/// Backward-compatible wrapper generating Daily Orders for starter Riverbank.
#[allow(dead_code)]
pub fn generate_daily_orders(
    date_yyyy_mm_dd: &str,
    cfg: &GameConfig,
) -> Vec<crate::core::state::DailyOrder> {
    generate_daily_orders_for_biomes(date_yyyy_mm_dd, &["cozy_riverbank".to_string()], cfg)
}

/// Update daily order progress on catch; returns `true` if any order just reached completion.
pub fn record_catch_for_daily_orders(
    orders: &mut [crate::core::state::DailyOrder],
    outcome: &crate::core::fishing::CatchOutcome,
    cfg: &GameConfig,
) -> bool {
    use crate::core::state::DailyOrderKind;

    let is_fish = cfg
        .find_item(&outcome.item_id)
        .map(|i| i.is_fish)
        .unwrap_or(false);
    let mut newly_completed = false;

    for ord in orders.iter_mut() {
        if ord.claimed || ord.progress >= ord.target {
            continue;
        }
        let matched = match &ord.kind {
            DailyOrderKind::CatchSpecies { item_id } => outcome.item_id == *item_id,
            DailyOrderKind::CatchTrophyOrRare => {
                is_fish
                    && (outcome.grade >= 2
                        || outcome.rarity == "Rare"
                        || outcome.rarity == "Mythic")
            }
            DailyOrderKind::CatchAnyOrHook { require_perfect } => {
                if *require_perfect {
                    outcome.perfect_hook
                } else {
                    is_fish
                }
            }
        };
        if matched {
            ord.progress = (ord.progress + 1).min(ord.target);
            if ord.progress >= ord.target {
                newly_completed = true;
            }
        }
    }
    newly_completed
}

/// Claim a completed daily order; returns `(coins, bait_id, bait_qty)` if newly claimed.
pub fn claim_daily_order(save: &mut SaveData, idx: usize) -> Option<(u32, String, u32)> {
    let ord = save.daily_orders.get_mut(idx)?;
    if ord.claimed || ord.progress < ord.target {
        return None;
    }
    ord.claimed = true;
    let coins = ord.reward_coins;
    let bait_id = ord.reward_bait_id.clone();
    let bait_qty = ord.reward_bait_qty;

    save.coins = save.coins.saturating_add(coins);
    if bait_qty > 0 && !bait_id.is_empty() {
        *save.bait_counts.entry(bait_id.clone()).or_insert(0) += bait_qty;
    }
    Some((coins, bait_id, bait_qty))
}

/// Toggle task completion. Awards +1 `bait_star` and +5 Coins STRICTLY ONCE per unique task.
/// Returns `true` if the one-time reward was newly granted.
pub fn toggle_task_complete(save: &mut SaveData, task_id: &str, cfg: &GameConfig) -> bool {
    if let Some(task) = save.tasks.iter_mut().find(|t| t.id == task_id) {
        task.completed = !task.completed;
        if task.completed && !task.rewarded {
            task.rewarded = true;
            *save.bait_counts.entry("bait_star".to_string()).or_insert(0) += 1;
            save.coins = save.coins.saturating_add(cfg.task_reward_coins);
            return true;
        }
    }
    false
}
