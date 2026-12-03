use crate::core::config::{GameConfig, ItemDef};
use crate::core::state::{TimeOfDay, WeatherKind};
use crate::net::protocol::BaitNetworkSummary;

pub const BITE_WINDOW_SECS: f64 = 2.2;
pub const CAUGHT_CELEBRATION_SECS: f64 = 2.0;

/// Future-proof Custom Bait Alchemy (*Racik Umpan Sendiri*) effect profile.
///
/// Phase M1 maps the existing preset baits (`bait_worm`, `bait_moss`, `bait_firefly`, `bait_star`)
/// cleanly into this struct. Phase M2 (3-slot Base + Scent + Additive crafting) plugs directly
/// into `BaitEffectProfile` & `BaitNetworkSummary` without changing any multiplayer wire format!
#[derive(Debug, Clone, Default)]
#[allow(dead_code)]
pub struct BaitEffectProfile {
    pub bait_id: String,
    pub bait_name: String,
    pub base_id: Option<String>,
    pub scent_id: Option<String>,
    pub additive_id: Option<String>,
    pub bite_speed_bonus: f64,
    pub luck_bonus: f64,
    pub weight_bonus: f64,
}

impl BaitEffectProfile {
    pub fn from_equipped_id(bait_id: &str) -> Option<Self> {
        match bait_id {
            "bait_worm" => Some(Self {
                bait_id: bait_id.to_string(),
                bait_name: "River Worm".to_string(),
                base_id: Some("base_worm".to_string()),
                bite_speed_bonus: 0.25,
                ..Default::default()
            }),
            "bait_moss" => Some(Self {
                bait_id: bait_id.to_string(),
                bait_name: "Moss Pellet".to_string(),
                base_id: Some("base_moss".to_string()),
                bite_speed_bonus: 0.12,
                luck_bonus: 0.10,
                ..Default::default()
            }),
            "bait_firefly" => Some(Self {
                bait_id: bait_id.to_string(),
                bait_name: "Firefly Lure".to_string(),
                base_id: Some("base_insect".to_string()),
                additive_id: Some("add_glow".to_string()),
                luck_bonus: 0.25,
                ..Default::default()
            }),
            "bait_star" => Some(Self {
                bait_id: bait_id.to_string(),
                bait_name: "Starlight Bait".to_string(),
                base_id: Some("base_starlight".to_string()),
                scent_id: Some("scent_celestial".to_string()),
                luck_bonus: 0.65,
                weight_bonus: 0.15,
                ..Default::default()
            }),
            _ => None,
        }
    }

    pub fn to_network_summary(&self) -> BaitNetworkSummary {
        BaitNetworkSummary {
            bait_id: self.bait_id.clone(),
            bait_name: self.bait_name.clone(),
            base_id: self.base_id.clone(),
            scent_id: self.scent_id.clone(),
            additive_id: self.additive_id.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FishingPhase {
    BreakCoffee,
    Casting,
    Waiting,
    Reeling,
    Caught {
        item_id: String,
        sprite_id: String,
        rarity: String,
        used_star_bait: bool,
        grade: u8,
        perfect_hook: bool,
        is_new_species: bool,
        is_new_record: bool,
    },
}

#[derive(Debug, Clone)]
pub struct CatchOutcome {
    pub item_id: String,
    pub sprite_id: String,
    pub rarity: String,
    pub weight_g: u32,
    pub grade: u8,
    pub used_star_bait: bool,
    pub perfect_hook: bool,
    pub bonus_coins: u32,
    pub bonus_star_bait: bool,
}

#[derive(Debug, Clone)]
pub struct FishingMachine {
    pub phase: FishingPhase,
    pub phase_elapsed: f64,
    pub wait_target_secs: f64,
    pub splash_timer: f64,
    pub manual_cast_active: bool,
    pending_catch: Option<CatchOutcome>,
}

impl Default for FishingMachine {
    fn default() -> Self {
        Self {
            phase: FishingPhase::BreakCoffee,
            phase_elapsed: 0.0,
            wait_target_secs: 10.0,
            splash_timer: 0.0,
            manual_cast_active: false,
            pending_catch: None,
        }
    }
}

impl FishingMachine {
    /// Compute Trophy Star Grade (`1..=3`) from catch weight within species `[min, max]`.
    /// - `< 60%` of span => `1` star
    /// - `60%..84%`      => `2` stars
    /// - `>= 85%`        => `3` stars (Trophy!)
    pub fn compute_grade(item: &ItemDef, weight_g: u32) -> u8 {
        if !item.is_fish {
            return 1;
        }
        let span = item.max_weight_g.saturating_sub(item.min_weight_g).max(1) as f64;
        let ratio = (weight_g.saturating_sub(item.min_weight_g) as f64) / span;
        if ratio >= 0.85 {
            3
        } else if ratio >= 0.60 {
            2
        } else {
            1
        }
    }

    pub fn compute_catch_interval_ext(
        cfg: &GameConfig,
        total_speed_mult: f64,
        bait_speed_reduction: f64,
        fast_demo: bool,
        rng: &mut fastrand::Rng,
    ) -> f64 {
        let base = if fast_demo {
            cfg.fast_demo_catch_interval_secs
        } else {
            cfg.base_catch_interval_secs
        };
        let mut secs = base / total_speed_mult.max(0.1);
        if bait_speed_reduction > 0.0 {
            secs *= (1.0 - bait_speed_reduction).clamp(0.5, 1.0);
        }
        // +/- 15% natural variance
        let jitter = 0.85 + rng.f64() * 0.30;
        (secs * jitter).max(1.8)
    }

    #[allow(dead_code)]
    pub fn compute_catch_interval(
        cfg: &GameConfig,
        rod_speed_mult: f64,
        worm_equipped: bool,
        fast_demo: bool,
        rng: &mut fastrand::Rng,
    ) -> f64 {
        let red = if worm_equipped {
            cfg.bait_worm_speed_reduction
        } else {
            0.0
        };
        Self::compute_catch_interval_ext(cfg, rod_speed_mult, red, fast_demo, rng)
    }

    pub fn effective_weights_biome<'a>(
        cfg: &'a GameConfig,
        biome_id: &str,
        tod: TimeOfDay,
        weather: WeatherKind,
        total_luck: f64,
        firefly_bait: bool,
    ) -> Vec<(&'a ItemDef, f64)> {
        let luck = total_luck.clamp(0.0, 2.0);
        cfg.items
            .iter()
            .filter(|item| item.matches_biome(biome_id))
            .map(|item| {
                let mut w = item.base_weight;
                match item.time_bonus.as_str() {
                    "morning_10" if tod == TimeOfDay::Morning => w *= 1.10,
                    "morning_20" if tod == TimeOfDay::Morning => w *= 1.25,
                    "day_15" if tod == TimeOfDay::Day => w *= 1.20,
                    "evening_25" if tod == TimeOfDay::Evening => w *= 1.35,
                    "night_15" if tod == TimeOfDay::Night => w *= 1.15,
                    "night_25" if tod == TimeOfDay::Night => w *= 1.35,
                    "luck_boosted" => w *= 1.0 + luck * 2.0,
                    "luck_strong" => w *= 1.0 + luck * 4.5,
                    _ => {}
                }
                match weather {
                    WeatherKind::CozyRain => {
                        if matches!(
                            item.id.as_str(),
                            "fish_catfish"
                                | "fish_eel"
                                | "fish_turtle"
                                | "fish_snakehead"
                                | "fish_gorge_crab"
                                | "fish_bamboo_eel"
                                | "fish_reef_crab"
                                | "fish_reef_squid"
                                | "fish_copper_loach"
                                | "fish_autumn_crayfish"
                                | "fish_snow_smelt"
                                | "fish_glacier_crayfish"
                        ) {
                            w *= 1.25;
                        }
                    }
                    WeatherKind::Misty => {
                        if matches!(
                            item.id.as_str(),
                            "fish_koi"
                                | "fish_arowana"
                                | "fish_golden_carp"
                                | "fish_spirit_koi"
                                | "fish_mist_loach"
                                | "fish_emerald_perch"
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
                        ) {
                            w *= 1.30;
                        }
                    }
                    WeatherKind::Sunny | WeatherKind::Breezy => {}
                }
                if firefly_bait
                    && matches!(
                        item.id.as_str(),
                        "fish_eel"
                            | "fish_arowana"
                            | "fish_spirit_koi"
                            | "fish_bamboo_eel"
                            | "fish_cloud_koi"
                            | "fish_mist_dragon"
                            | "fish_reef_squid"
                            | "fish_seahorse"
                            | "fish_pearl_manta"
                            | "fish_golden_medaka"
                            | "fish_harvest_salmon"
                            | "fish_ember_koi"
                    )
                {
                    w *= 1.45;
                }
                (item, w.max(0.01))
            })
            .collect()
    }

    #[allow(dead_code)]
    pub fn effective_weights_ext(
        cfg: &GameConfig,
        tod: TimeOfDay,
        weather: WeatherKind,
        total_luck: f64,
        firefly_bait: bool,
    ) -> Vec<(&ItemDef, f64)> {
        Self::effective_weights_biome(cfg, "cozy_riverbank", tod, weather, total_luck, firefly_bait)
    }

    #[allow(dead_code)]
    pub fn effective_weights(
        cfg: &GameConfig,
        tod: TimeOfDay,
        total_luck: f64,
    ) -> Vec<(&ItemDef, f64)> {
        Self::effective_weights_biome(cfg, "cozy_riverbank", tod, WeatherKind::Sunny, total_luck, false)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn roll_catch_biome(
        cfg: &GameConfig,
        biome_id: &str,
        tod: TimeOfDay,
        weather: WeatherKind,
        total_luck: f64,
        weight_bonus: f64,
        used_star_bait: bool,
        firefly_bait: bool,
        rng: &mut fastrand::Rng,
    ) -> CatchOutcome {
        let table =
            Self::effective_weights_biome(cfg, biome_id, tod, weather, total_luck, firefly_bait);
        let total: f64 = table.iter().map(|(_, w)| *w).sum();
        let mut pick = rng.f64() * total;
        let mut chosen = table[0].0;
        for (item, weight) in &table {
            if pick <= *weight {
                chosen = *item;
                break;
            }
            pick -= *weight;
        }
        let span = chosen.max_weight_g.saturating_sub(chosen.min_weight_g).max(1);
        let raw_weight = chosen.min_weight_g + rng.u32(0..=span);
        let weight_g = if chosen.is_fish && weight_bonus > 0.0 {
            let boosted = ((raw_weight as f64) * (1.0 + weight_bonus)).round() as u32;
            boosted.min(chosen.max_weight_g).max(raw_weight)
        } else {
            raw_weight
        };
        let grade = Self::compute_grade(chosen, weight_g);
        CatchOutcome {
            item_id: chosen.id.clone(),
            sprite_id: chosen.sprite_id.clone(),
            rarity: chosen.rarity.clone(),
            weight_g,
            grade,
            used_star_bait,
            perfect_hook: false,
            bonus_coins: 0,
            bonus_star_bait: false,
        }
    }

    #[allow(clippy::too_many_arguments)]
    #[allow(dead_code)]
    pub fn roll_catch_ext(
        cfg: &GameConfig,
        tod: TimeOfDay,
        weather: WeatherKind,
        total_luck: f64,
        weight_bonus: f64,
        used_star_bait: bool,
        firefly_bait: bool,
        rng: &mut fastrand::Rng,
    ) -> CatchOutcome {
        Self::roll_catch_biome(
            cfg,
            "cozy_riverbank",
            tod,
            weather,
            total_luck,
            weight_bonus,
            used_star_bait,
            firefly_bait,
            rng,
        )
    }

    #[allow(dead_code)]
    pub fn roll_catch(
        cfg: &GameConfig,
        tod: TimeOfDay,
        total_luck: f64,
        used_star_bait: bool,
        rng: &mut fastrand::Rng,
    ) -> CatchOutcome {
        Self::roll_catch_biome(
            cfg,
            "cozy_riverbank",
            tod,
            WeatherKind::Sunny,
            total_luck,
            0.0,
            used_star_bait,
            false,
            rng,
        )
    }

    /// Optional active click during the `Reeling` (`!`) bite window.
    /// Boosts weight by +25% (higher Trophy chance), grants +5C bonus & 20% chance for +1 Star Bait,
    /// and lands the fish immediately with extra splash! Ignoring `!` still auto-catches cleanly.
    pub fn try_quick_hook(
        &mut self,
        cfg: &GameConfig,
        rng: &mut fastrand::Rng,
    ) -> Option<CatchOutcome> {
        if self.phase != FishingPhase::Reeling {
            return None;
        }
        let mut outcome = self.pending_catch.take()?;
        if let Some(item) = cfg.find_item(&outcome.item_id) {
            if item.is_fish {
                let max_jumbo = ((item.max_weight_g as f64) * 1.15).round() as u32;
                let boosted = ((outcome.weight_g as f64) * 1.25).round() as u32;
                outcome.weight_g = boosted.min(max_jumbo).max(outcome.weight_g);
                outcome.grade = Self::compute_grade(item, outcome.weight_g);
            }
        }
        outcome.perfect_hook = true;
        outcome.bonus_coins = 5;
        outcome.bonus_star_bait = rng.f64() < 0.20;

        self.splash_timer = 0.45;
        self.phase = FishingPhase::Caught {
            item_id: outcome.item_id.clone(),
            sprite_id: outcome.sprite_id.clone(),
            rarity: outcome.rarity.clone(),
            used_star_bait: outcome.used_star_bait,
            grade: outcome.grade,
            perfect_hook: true,
            is_new_species: false,
            is_new_record: false,
        };
        self.phase_elapsed = 0.0;
        Some(outcome)
    }

    /// Trigger one relaxed manual cast while resting in `BreakCoffee` (paused or on break).
    pub fn trigger_manual_cast(&mut self, fast_demo: bool, rng: &mut fastrand::Rng) -> bool {
        if self.phase != FishingPhase::BreakCoffee {
            return false;
        }
        self.manual_cast_active = true;
        self.phase = FishingPhase::Casting;
        self.phase_elapsed = 0.0;
        self.wait_target_secs = if fast_demo {
            2.5 + rng.f64() * 1.5
        } else {
            4.5 + rng.f64() * 2.5
        };
        true
    }

    /// Stamp `NEW!` and `REC!` celebration badges onto the current `Caught` phase.
    pub fn mark_catch_celebration(&mut self, is_new_species: bool, is_new_record: bool) {
        if let FishingPhase::Caught {
            is_new_species: ref mut ns,
            is_new_record: ref mut nr,
            ..
        } = self.phase
        {
            *ns = is_new_species;
            *nr = is_new_record;
        }
    }

    /// Advance auto-fishing state machine. Returns `Some(CatchOutcome)` at the exact moment a catch lands.
    #[allow(clippy::too_many_arguments)]
    pub fn tick(
        &mut self,
        dt: f64,
        is_actively_focusing: bool,
        cfg: &GameConfig,
        active_biome_id: &str,
        tod: TimeOfDay,
        weather: WeatherKind,
        total_speed_mult: f64,
        base_luck_total: f64,
        weight_bonus: f64,
        bait_speed_reduction: f64,
        star_available: bool,
        firefly_available: bool,
        fast_demo: bool,
        rng: &mut fastrand::Rng,
    ) -> Option<CatchOutcome> {
        if self.splash_timer > 0.0 {
            self.splash_timer = (self.splash_timer - dt).max(0.0);
        }

        if is_actively_focusing {
            self.manual_cast_active = false;
        } else if !self.manual_cast_active {
            self.phase = FishingPhase::BreakCoffee;
            self.phase_elapsed = 0.0;
            self.pending_catch = None;
            return None;
        }

        self.phase_elapsed += dt;

        match &self.phase {
            FishingPhase::BreakCoffee => {
                self.phase = FishingPhase::Casting;
                self.phase_elapsed = 0.0;
                self.wait_target_secs = Self::compute_catch_interval_ext(
                    cfg,
                    total_speed_mult,
                    bait_speed_reduction,
                    fast_demo,
                    rng,
                );
                None
            }
            FishingPhase::Casting => {
                // Cast plays once for 0.5s, then triggers splash and enters Waiting
                if self.phase_elapsed >= 0.5 {
                    self.phase = FishingPhase::Waiting;
                    self.phase_elapsed = 0.0;
                    self.splash_timer = 0.4;
                }
                None
            }
            FishingPhase::Waiting => {
                if self.phase_elapsed >= self.wait_target_secs {
                    let bait_luck = if star_available {
                        cfg.bait_star_luck_bonus
                    } else if firefly_available {
                        cfg.bait_firefly_luck_bonus
                    } else {
                        0.0
                    };
                    let total_luck = base_luck_total + bait_luck;
                    let outcome = Self::roll_catch_biome(
                        cfg,
                        active_biome_id,
                        tod,
                        weather,
                        total_luck,
                        weight_bonus,
                        star_available,
                        firefly_available,
                        rng,
                    );
                    self.pending_catch = Some(outcome);
                    self.phase = FishingPhase::Reeling;
                    self.phase_elapsed = 0.0;
                }
                None
            }
            FishingPhase::Reeling => {
                // Bite / Reel plays for 2.2s (cozy optional Quick-Hook window), then auto-catches!
                if self.phase_elapsed >= BITE_WINDOW_SECS {
                    self.splash_timer = 0.4;
                    if let Some(outcome) = self.pending_catch.take() {
                        self.phase = FishingPhase::Caught {
                            item_id: outcome.item_id.clone(),
                            sprite_id: outcome.sprite_id.clone(),
                            rarity: outcome.rarity.clone(),
                            used_star_bait: outcome.used_star_bait,
                            grade: outcome.grade,
                            perfect_hook: false,
                            is_new_species: false,
                            is_new_record: false,
                        };
                        self.phase_elapsed = 0.0;
                        return Some(outcome);
                    }
                    self.phase = FishingPhase::Casting;
                    self.phase_elapsed = 0.0;
                }
                None
            }
            FishingPhase::Caught { .. } => {
                // Celebrate for 2.0s, then either return to BreakCoffee (manual cast) or cast again seamlessly
                if self.phase_elapsed >= CAUGHT_CELEBRATION_SECS {
                    if !is_actively_focusing {
                        self.manual_cast_active = false;
                        self.phase = FishingPhase::BreakCoffee;
                        self.phase_elapsed = 0.0;
                    } else {
                        self.phase = FishingPhase::Casting;
                        self.phase_elapsed = 0.0;
                        self.wait_target_secs = Self::compute_catch_interval_ext(
                            cfg,
                            total_speed_mult,
                            bait_speed_reduction,
                            fast_demo,
                            rng,
                        );
                    }
                }
                None
            }
        }
    }

    pub fn bobber_visible(&self) -> bool {
        matches!(self.phase, FishingPhase::Waiting | FishingPhase::Reeling)
    }

    pub fn is_biting(&self) -> bool {
        matches!(self.phase, FishingPhase::Reeling)
    }

    pub fn splash_frame(&self) -> Option<usize> {
        if self.splash_timer <= 0.0 {
            return None;
        }
        let progress = 1.0 - (self.splash_timer / 0.45).clamp(0.0, 1.0);
        Some(((progress * 4.0).floor() as usize).min(3))
    }
}

