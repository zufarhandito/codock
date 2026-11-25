use crate::core::config::GameConfig;
use crate::core::state::{BasketItem, SaveData};

/// Deterministic hash of `YYYY-MM-DD` date string to select today's +30% featured fish.
pub fn daily_featured_fish_id(date_yyyy_mm_dd: &str, cfg: &GameConfig) -> String {
    let fishes = cfg.fish_items();
    if fishes.is_empty() {
        return "fish_carp".to_string();
    }
    // FNV-1a 64-bit hash — 100% deterministic across platforms and Rust versions
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in date_yyyy_mm_dd.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    let idx = (hash as usize) % fishes.len();
    fishes[idx].id.clone()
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

/// Sell a single item at index from basket; returns earned coins if sold.
pub fn sell_one(
    save: &mut SaveData,
    index: usize,
    featured_fish_id: &str,
    cfg: &GameConfig,
) -> Option<(BasketItem, u32)> {
    if index >= save.basket.len() {
        return None;
    }
    let item = save.basket.remove(index);
    let coins = sell_price_with_grade(&item.item_id, item.effective_grade(), featured_fish_id, cfg);
    save.coins = save.coins.saturating_add(coins);
    Some((item, coins))
}

/// Sell all items currently in basket; returns (count_sold, total_coins).
pub fn sell_all(
    save: &mut SaveData,
    featured_fish_id: &str,
    cfg: &GameConfig,
) -> (usize, u32) {
    let count = save.basket.len();
    if count == 0 {
        return (0, 0);
    }
    let mut total = 0u32;
    for item in save.basket.drain(..) {
        total = total.saturating_add(sell_price_with_grade(
            &item.item_id,
            item.effective_grade(),
            featured_fish_id,
            cfg,
        ));
    }
    save.coins = save.coins.saturating_add(total);
    (count, total)
}

pub fn buy_worm_pack(save: &mut SaveData, cfg: &GameConfig) -> bool {
    if save.coins < cfg.bait_worm_pack_price {
        return false;
    }
    save.coins -= cfg.bait_worm_pack_price;
    *save.bait_counts.entry("bait_worm".to_string()).or_insert(0) += cfg.bait_worm_pack_qty;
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
