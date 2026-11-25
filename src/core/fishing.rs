use crate::core::config::{GameConfig, ItemDef};
use crate::core::state::TimeOfDay;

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
    },
}

#[derive(Debug, Clone)]
pub struct CatchOutcome {
    pub item_id: String,
    pub sprite_id: String,
    pub rarity: String,
    pub weight_g: u32,
    pub used_star_bait: bool,
}

#[derive(Debug, Clone)]
pub struct FishingMachine {
    pub phase: FishingPhase,
    pub phase_elapsed: f64,
    pub wait_target_secs: f64,
    pub splash_timer: f64,
    pending_catch: Option<CatchOutcome>,
}

impl Default for FishingMachine {
    fn default() -> Self {
        Self {
            phase: FishingPhase::BreakCoffee,
            phase_elapsed: 0.0,
            wait_target_secs: 10.0,
            splash_timer: 0.0,
            pending_catch: None,
        }
    }
}

impl FishingMachine {
    pub fn compute_catch_interval(
        cfg: &GameConfig,
        rod_speed_mult: f64,
        worm_equipped: bool,
        fast_demo: bool,
        rng: &mut fastrand::Rng,
    ) -> f64 {
        let base = if fast_demo {
            cfg.fast_demo_catch_interval_secs
        } else {
            cfg.base_catch_interval_secs
        };
        let mut secs = base / rod_speed_mult.max(0.1);
        if worm_equipped {
            secs *= (1.0 - cfg.bait_worm_speed_reduction).clamp(0.5, 1.0);
        }
        // +/- 15% natural variance
        let jitter = 0.85 + rng.f64() * 0.30;
        (secs * jitter).max(2.0)
    }

    pub fn effective_weights(
        cfg: &GameConfig,
        tod: TimeOfDay,
        total_luck: f64,
    ) -> Vec<(&ItemDef, f64)> {
        let luck = total_luck.clamp(0.0, 1.5);
        cfg.items
            .iter()
            .map(|item| {
                let mut w = item.base_weight;
                match item.time_bonus.as_str() {
                    "night_15" if tod == TimeOfDay::Night => w *= 1.15,
                    "morning_10" if tod == TimeOfDay::Morning => w *= 1.10,
                    "luck_boosted" => w *= 1.0 + luck * 2.0,
                    "luck_strong" => w *= 1.0 + luck * 4.5,
                    _ => {}
                }
                (item, w.max(0.01))
            })
            .collect()
    }

    pub fn roll_catch(
        cfg: &GameConfig,
        tod: TimeOfDay,
        total_luck: f64,
        used_star_bait: bool,
        rng: &mut fastrand::Rng,
    ) -> CatchOutcome {
        let table = Self::effective_weights(cfg, tod, total_luck);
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
        let weight_g = chosen.min_weight_g + rng.u32(0..=span);
        CatchOutcome {
            item_id: chosen.id.clone(),
            sprite_id: chosen.sprite_id.clone(),
            rarity: chosen.rarity.clone(),
            weight_g,
            used_star_bait,
        }
    }

    /// Advance auto-fishing state machine. Returns `Some(CatchOutcome)` at the exact moment a catch lands.
    #[allow(clippy::too_many_arguments)]
    pub fn tick(
        &mut self,
        dt: f64,
        is_actively_focusing: bool,
        cfg: &GameConfig,
        tod: TimeOfDay,
        rod_speed_mult: f64,
        rod_base_luck: f64,
        focus_luck: f64,
        worm_available: bool,
        star_available: bool,
        fast_demo: bool,
        rng: &mut fastrand::Rng,
    ) -> Option<CatchOutcome> {
        if self.splash_timer > 0.0 {
            self.splash_timer = (self.splash_timer - dt).max(0.0);
        }

        if !is_actively_focusing {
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
                self.wait_target_secs = Self::compute_catch_interval(
                    cfg,
                    rod_speed_mult,
                    worm_available,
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
                    let star_bonus = if star_available {
                        cfg.bait_star_luck_bonus
                    } else {
                        0.0
                    };
                    let total_luck = focus_luck + rod_base_luck + star_bonus;
                    let outcome = Self::roll_catch(cfg, tod, total_luck, star_available, rng);
                    self.pending_catch = Some(outcome);
                    self.phase = FishingPhase::Reeling;
                    self.phase_elapsed = 0.0;
                }
                None
            }
            FishingPhase::Reeling => {
                // Bite / Reel plays for 1.5s, then transitions to Caught & awards fish!
                if self.phase_elapsed >= 1.5 {
                    self.splash_timer = 0.4;
                    if let Some(outcome) = self.pending_catch.take() {
                        self.phase = FishingPhase::Caught {
                            item_id: outcome.item_id.clone(),
                            sprite_id: outcome.sprite_id.clone(),
                            rarity: outcome.rarity.clone(),
                            used_star_bait: outcome.used_star_bait,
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
                // Celebrate for 1.5s, then cast again seamlessly
                if self.phase_elapsed >= 1.5 {
                    self.phase = FishingPhase::Casting;
                    self.phase_elapsed = 0.0;
                    self.wait_target_secs = Self::compute_catch_interval(
                        cfg,
                        rod_speed_mult,
                        worm_available,
                        fast_demo,
                        rng,
                    );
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
        let progress = 1.0 - (self.splash_timer / 0.4).clamp(0.0, 1.0);
        Some(((progress * 4.0).floor() as usize).min(3))
    }
}
