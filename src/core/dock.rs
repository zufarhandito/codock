use serde::{Deserialize, Serialize};

use crate::core::state::UiMode;
use crate::renderer::scene::{MIN_H, MIN_W};
use crate::renderer::ui::{EXP_H, EXP_W, POPOVER_H, POPOVER_W};

/// Logical pixel dimensions for the 3 distinct Multi-Edge Smart Notch designs:
/// 1. Top Edge — Lush Organic Overhanging Biome Strip (foliage breaks past edges into alpha=0)
pub const NOTCH_TOP_IDLE_W: u32 = 136;
pub const NOTCH_TOP_IDLE_H: u32 = 26;
pub const NOTCH_TOP_BITE_W: u32 = 148;
pub const NOTCH_TOP_BITE_H: u32 = 26;
pub const NOTCH_TOP_CATCH_W: u32 = 172;
pub const NOTCH_TOP_CATCH_H: u32 = 30;

/// 2. Left / Right Edge — Slim Living Bookmark Tab (~20% slimmer than 22px!)
pub const NOTCH_V_IDLE_W: u32 = 18;
pub const NOTCH_V_IDLE_H: u32 = 60;
pub const NOTCH_V_BITE_W: u32 = 114;
pub const NOTCH_V_BITE_H: u32 = 22;
pub const NOTCH_V_CATCH_W: u32 = 152;
pub const NOTCH_V_CATCH_H: u32 = 26;

/// 3. Bottom Edge — Full-Taskbar Transparent Lush Promenade (100% click-through sky!)
pub const BOTTOM_PROMENADE_H: u32 = 44;
pub const BOTTOM_PROMENADE_DEFAULT_W: u32 = 460;
pub const BOTTOM_PROMENADE_MAX_W: u32 = 1280;

/// Wooden bay dimensions cradling the default 180x90 diorama on Top / Left / Right edges.
#[allow(dead_code)]
pub const BAY_W: u32 = MIN_W + 4; // 184
#[allow(dead_code)]
pub const BAY_H: u32 = MIN_H + 4; // 94

/// Screen-pixel distance from a monitor edge that triggers magnetic edge snapping on drop.
pub const SNAP_THRESHOLD_PX: i32 = 36;
/// Keep Top Notch clear of maximized Windows `_ [] X` caption buttons at top-right.
pub const TOP_RIGHT_SAFE_MARGIN_PX: i32 = 148;

pub const HOVER_INTENT_SECS: f64 = 0.13;
pub const LEAVE_GRACE_SECS: f64 = 0.45;
pub const REVEAL_OPEN_SECS: f64 = 0.24;
pub const REVEAL_CLOSE_SECS: f64 = 0.26;
pub const MORPH_OPEN_SECS: f64 = 0.18;
pub const MORPH_CLOSE_SECS: f64 = 0.22;
pub const CATCH_TOAST_SECS: f64 = 3.0;
pub const SNAP_SLIDE_SECS: f64 = 0.20;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DockEdge {
    Floating,
    Top,
    Bottom,
    Left,
    Right,
}

impl Default for DockEdge {
    fn default() -> Self {
        DockEdge::Bottom
    }
}

impl DockEdge {
    pub fn is_docked(self) -> bool {
        self != DockEdge::Floating
    }

    pub fn is_vertical(self) -> bool {
        matches!(self, DockEdge::Left | DockEdge::Right)
    }

    pub fn short_tag(self) -> &'static str {
        match self {
            DockEdge::Floating => "FLT",
            DockEdge::Top => "TOP",
            DockEdge::Bottom => "BOT",
            DockEdge::Left => "LFT",
            DockEdge::Right => "RGT",
        }
    }

    pub fn snap_banner(self) -> &'static str {
        match self {
            DockEdge::Floating => "FLOAT",
            DockEdge::Top => "SNAP: TOP NOTCH",
            DockEdge::Bottom => "SNAP: TASKBAR",
            DockEdge::Left => "SNAP: LEFT EDGE",
            DockEdge::Right => "SNAP: RIGHT EDGE",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkArea {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl WorkArea {
    pub fn width(self) -> i32 {
        (self.right - self.left).max(1)
    }

    pub fn height(self) -> i32 {
        (self.bottom - self.top).max(1)
    }

    pub fn origin(self) -> [i32; 2] {
        [self.left, self.top]
    }

    pub fn contains_point(self, px: i32, py: i32) -> bool {
        px >= self.left && px < self.right && py >= self.top && py < self.bottom
    }

    /// Squared Euclidean distance from `(px, py)` to the nearest point inside this work area
    /// (`0` if the point is inside). Used for multi-monitor nearest fallback (e.g. cursor on taskbar).
    pub fn distance_sq_to_point(self, px: i32, py: i32) -> i64 {
        let dx = if px < self.left {
            (self.left - px) as i64
        } else if px >= self.right {
            (px - (self.right - 1)) as i64
        } else {
            0
        };
        let dy = if py < self.top {
            (self.top - py) as i64
        } else if py >= self.bottom {
            (py - (self.bottom - 1)) as i64
        } else {
            0
        };
        dx * dx + dy * dy
    }

    pub fn clamp_window_pos(self, wx: i32, wy: i32, ww: i32, wh: i32) -> (i32, i32) {
        let x = wx.clamp(self.left, (self.right - ww).max(self.left));
        let y = wy.clamp(self.top, (self.bottom - wh).max(self.top));
        (x, y)
    }
}

/// Select the monitor containing `(px, py)`, or the nearest monitor if the point lies slightly
/// outside all work areas (for example, over a taskbar or display border).
pub fn select_monitor_for_point(px: i32, py: i32, monitors: &[WorkArea]) -> Option<WorkArea> {
    if monitors.is_empty() {
        return None;
    }
    if let Some(&m) = monitors.iter().find(|m| m.contains_point(px, py)) {
        return Some(m);
    }
    monitors
        .iter()
        .copied()
        .min_by_key(|m| m.distance_sq_to_point(px, py))
}

/// Select the monitor with the largest overlap area with the window rectangle, falling back to
/// the monitor nearest the window center if completely outside.
#[allow(dead_code)]
pub fn select_monitor_for_rect(
    wx: i32,
    wy: i32,
    ww: i32,
    wh: i32,
    monitors: &[WorkArea],
) -> Option<WorkArea> {
    if monitors.is_empty() {
        return None;
    }
    let rx2 = wx + ww;
    let ry2 = wy + wh;
    let mut best: Option<(i64, WorkArea)> = None;
    for &m in monitors {
        let ox = (rx2.min(m.right) - wx.max(m.left)).max(0) as i64;
        let oy = (ry2.min(m.bottom) - wy.max(m.top)).max(0) as i64;
        let area = ox * oy;
        if area > 0 && best.map(|(ba, _)| area > ba).unwrap_or(true) {
            best = Some((area, m));
        }
    }
    best.map(|(_, m)| m)
        .or_else(|| select_monitor_for_point(wx + ww / 2, wy + wh / 2, monitors))
}

/// Resolve a persisted `dock_monitor_origin` (`[left, top]`) against the live monitor list.
/// Gracefully falls back to `primary` if an external display was disconnected.
pub fn resolve_monitor_by_origin(
    saved_origin: Option<[i32; 2]>,
    monitors: &[WorkArea],
    primary: WorkArea,
) -> WorkArea {
    let Some([ox, oy]) = saved_origin else {
        return primary;
    };
    if let Some(&exact) = monitors.iter().find(|m| m.left == ox && m.top == oy) {
        return exact;
    }
    // Tolerate slight taskbar/DPI work-area shifts on the same physical monitor
    if let Some(&containing) = monitors.iter().find(|m| m.contains_point(ox + 16, oy + 16)) {
        return containing;
    }
    primary
}

/// Multi-monitor magnetic edge detection: identifies the monitor under the cursor (or dragged
/// window) and evaluates magnetic snapping against that monitor's work area.
pub fn detect_drop_edge_multi(
    wx: i32,
    wy: i32,
    ww: i32,
    wh: i32,
    cursor_x: i32,
    cursor_y: i32,
    monitors: &[WorkArea],
    fallback: WorkArea,
) -> (WorkArea, DockEdge) {
    let target = select_monitor_for_point(cursor_x, cursor_y, monitors)
        .or_else(|| select_monitor_for_rect(wx, wy, ww, wh, monitors))
        .unwrap_or(fallback);
    let edge = detect_drop_edge(wx, wy, ww, wh, target);
    (target, edge)
}

#[derive(Debug, Clone)]
pub struct SnapSlide {
    pub from_x: f64,
    pub from_y: f64,
    pub to_x: f64,
    pub to_y: f64,
    pub elapsed: f64,
    pub duration: f64,
}

impl SnapSlide {
    pub fn new(from_x: i32, from_y: i32, to_x: i32, to_y: i32) -> Self {
        Self {
            from_x: from_x as f64,
            from_y: from_y as f64,
            to_x: to_x as f64,
            to_y: to_y as f64,
            elapsed: 0.0,
            duration: SNAP_SLIDE_SECS,
        }
    }

    pub fn progress(&self) -> f64 {
        (self.elapsed / self.duration.max(0.01)).clamp(0.0, 1.0)
    }

    pub fn is_done(&self) -> bool {
        self.elapsed >= self.duration
    }

    pub fn current_pos(&self) -> (i32, i32) {
        let e = ease_out_cubic(self.progress());
        let x = (self.from_x + (self.to_x - self.from_x) * e).round() as i32;
        let y = (self.from_y + (self.to_y - self.from_y) * e).round() as i32;
        (x, y)
    }
}

#[derive(Debug, Clone)]
pub struct NotchCatchToast {
    pub sprite_id: String,
    pub title: String,
    pub subtitle: String,
    pub rarity: String,
    pub grade: u8,
    pub perfect_hook: bool,
    pub timer: f64,
    pub duration: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskbarFrogPhase {
    Sitting,
    Crouching,
    Jumping,
    Landing,
    Sleeping,
}

/// Optional cozy treasure discovered by Si Kodock while hopping along the Bottom Promenade.
#[derive(Debug, Clone, PartialEq)]
pub struct FrogFind {
    pub x: i32,
    pub sprite_id: &'static str,
    pub material_id: Option<&'static str>,
    pub bonus_coins: u32,
    pub timer: f64,
}

/// Autonomous mascot frog ("Si Kodock") hopping freely across the entire Windows taskbar
/// whenever Codock is collapsed on `DockEdge::Bottom`.
#[derive(Debug, Clone)]
pub struct TaskbarFrogState {
    pub x: f64,
    pub y_lift: f64,
    pub facing_right: bool,
    pub phase: TaskbarFrogPhase,
    pub phase_elapsed: f64,
    pub phase_duration: f64,
    pub jump_start_x: f64,
    pub jump_target_x: f64,
    pub jump_arc_h: f64,
    pub blessing_cooldown: f64,
    pub sparkle_timer: f64,
    pub celebration_hops: u8,
    pub find_cooldown: f64,
    pub active_find: Option<FrogFind>,
}

impl Default for TaskbarFrogState {
    fn default() -> Self {
        Self {
            x: 112.0,
            y_lift: 0.0,
            facing_right: true,
            phase: TaskbarFrogPhase::Sitting,
            phase_elapsed: 0.0,
            phase_duration: 1.8,
            jump_start_x: 112.0,
            jump_target_x: 112.0,
            jump_arc_h: 16.0,
            blessing_cooldown: 0.0,
            sparkle_timer: 0.0,
            celebration_hops: 0,
            find_cooldown: 22.0,
            active_find: None,
        }
    }
}

impl TaskbarFrogState {
    pub fn is_jumping(&self) -> bool {
        matches!(
            self.phase,
            TaskbarFrogPhase::Crouching | TaskbarFrogPhase::Jumping | TaskbarFrogPhase::Landing
        ) || self.sparkle_timer > 0.0
            || self.celebration_hops > 0
    }

    pub fn is_sleeping(&self) -> bool {
        self.phase == TaskbarFrogPhase::Sleeping
    }

    /// Trigger 3 joyful celebratory leaps on Pomodoro Focus completion!
    pub fn trigger_celebration(&mut self, promenade_w: u32) {
        let min_x = 18.0f64;
        let max_x = ((promenade_w as f64) - 30.0).max(min_x + 16.0);
        let dir = if self.facing_right { 1.0 } else { -1.0 };
        self.celebration_hops = 2;
        self.jump_start_x = self.x;
        self.jump_target_x = (self.x + dir * 24.0).clamp(min_x, max_x);
        self.jump_arc_h = 22.0;
        self.phase = TaskbarFrogPhase::Jumping;
        self.phase_elapsed = 0.0;
        self.phase_duration = 0.42;
        self.sparkle_timer = 2.4;
    }

    /// Collect any active taskbar treasure discovered by Si Kodock.
    pub fn collect_find(&mut self) -> Option<FrogFind> {
        let f = self.active_find.take();
        if f.is_some() {
            self.sparkle_timer = self.sparkle_timer.max(1.2);
        }
        f
    }

    pub fn tick(
        &mut self,
        dt: f64,
        promenade_w: u32,
        is_night: bool,
        fast_demo: bool,
        rng: &mut fastrand::Rng,
    ) {
        if self.blessing_cooldown > 0.0 {
            self.blessing_cooldown = (self.blessing_cooldown - dt).max(0.0);
        }
        if self.sparkle_timer > 0.0 {
            self.sparkle_timer = (self.sparkle_timer - dt).max(0.0);
        }
        if let Some(find) = &mut self.active_find {
            find.timer -= dt;
            if find.timer <= 0.0 {
                self.active_find = None;
            }
        } else if self.find_cooldown > 0.0 {
            self.find_cooldown = (self.find_cooldown - dt).max(0.0);
        }

        let min_x = 18.0f64;
        let max_x = ((promenade_w as f64) - 30.0).max(min_x + 16.0);
        self.x = self.x.clamp(min_x, max_x);

        self.phase_elapsed += dt;
        match self.phase {
            TaskbarFrogPhase::Sitting => {
                self.y_lift = 0.0;
                if self.phase_elapsed >= self.phase_duration {
                    // Cozy late-night nap chance when sitting calmly at Night!
                    if is_night && self.celebration_hops == 0 && rng.f64() < 0.38 {
                        self.phase = TaskbarFrogPhase::Sleeping;
                        self.phase_elapsed = 0.0;
                        self.phase_duration = if fast_demo {
                            4.5 + rng.f64() * 3.0
                        } else {
                            8.5 + rng.f64() * 5.5
                        };
                        return;
                    }
                    self.phase = TaskbarFrogPhase::Crouching;
                    self.phase_elapsed = 0.0;
                    self.phase_duration = 0.22;
                    // Turn around near monitor edges or occasionally on whim
                    if self.x <= min_x + 48.0 {
                        self.facing_right = true;
                    } else if self.x >= max_x - 48.0 {
                        self.facing_right = false;
                    } else if rng.f64() < 0.24 {
                        self.facing_right = !self.facing_right;
                    }
                }
            }
            TaskbarFrogPhase::Sleeping => {
                self.y_lift = 0.0;
                // Wake gently if daytime arrives or nap finishes
                if !is_night || self.phase_elapsed >= self.phase_duration {
                    self.phase = TaskbarFrogPhase::Sitting;
                    self.phase_elapsed = 0.0;
                    self.phase_duration = 1.2 + rng.f64() * 1.2;
                }
            }
            TaskbarFrogPhase::Crouching => {
                self.y_lift = 0.0;
                if self.phase_elapsed >= self.phase_duration {
                    let dist = 38.0 + rng.f64() * 38.0;
                    let dir = if self.facing_right { 1.0 } else { -1.0 };
                    self.jump_start_x = self.x;
                    self.jump_target_x = (self.x + dir * dist).clamp(min_x, max_x);
                    if (self.jump_target_x - self.jump_start_x).abs() < 8.0 {
                        self.facing_right = !self.facing_right;
                        let dir2 = if self.facing_right { 1.0 } else { -1.0 };
                        self.jump_target_x = (self.x + dir2 * dist).clamp(min_x, max_x);
                    }
                    self.jump_arc_h = 14.0 + rng.f64() * 8.0;
                    self.phase = TaskbarFrogPhase::Jumping;
                    self.phase_elapsed = 0.0;
                    self.phase_duration = 0.50;
                }
            }
            TaskbarFrogPhase::Jumping => {
                let u = (self.phase_elapsed / self.phase_duration.max(0.05)).clamp(0.0, 1.0);
                self.x = self.jump_start_x + (self.jump_target_x - self.jump_start_x) * u;
                self.y_lift = 4.0 * self.jump_arc_h * u * (1.0 - u);
                if self.phase_elapsed >= self.phase_duration {
                    self.x = self.jump_target_x;
                    self.y_lift = 0.0;
                    self.phase = TaskbarFrogPhase::Landing;
                    self.phase_elapsed = 0.0;
                    self.phase_duration = 0.16;
                }
            }
            TaskbarFrogPhase::Landing => {
                self.y_lift = 0.0;
                if self.phase_elapsed >= self.phase_duration {
                    // Chain celebratory hops right away on Pomodoro victory!
                    if self.celebration_hops > 0 {
                        self.celebration_hops -= 1;
                        self.facing_right = !self.facing_right;
                        let dir = if self.facing_right { 1.0 } else { -1.0 };
                        self.jump_start_x = self.x;
                        self.jump_target_x = (self.x + dir * 24.0).clamp(min_x, max_x);
                        self.jump_arc_h = 20.0;
                        self.phase = TaskbarFrogPhase::Jumping;
                        self.phase_elapsed = 0.0;
                        self.phase_duration = 0.42;
                        self.sparkle_timer = self.sparkle_timer.max(1.2);
                        return;
                    }

                    // Occasionally discover a cozy treasure on the taskbar!
                    if self.active_find.is_none() && self.find_cooldown <= 0.0 && rng.f64() < 0.35 {
                        let fx = (self.x.round() as i32 + if self.facing_right { 16 } else { -18 })
                            .clamp(16, (promenade_w as i32 - 22).max(20));
                        let roll = rng.u8(0..4);
                        let (sprite_id, material_id, bonus_coins) = match roll {
                            0 => ("loot_bottle", Some("mat_river_pearl"), 5),
                            1 => ("mat_driftwood", Some("mat_driftwood"), 0),
                            2 => ("mat_river_moss", Some("mat_river_moss"), 0),
                            _ => ("mat_glow_pebble", Some("mat_glow_pebble"), 0),
                        };
                        self.active_find = Some(FrogFind {
                            x: fx,
                            sprite_id,
                            material_id,
                            bonus_coins,
                            timer: 45.0,
                        });
                        self.find_cooldown = if fast_demo {
                            12.0 + rng.f64() * 8.0
                        } else {
                            75.0 + rng.f64() * 45.0
                        };
                        self.sparkle_timer = self.sparkle_timer.max(1.0);
                    }

                    self.phase = TaskbarFrogPhase::Sitting;
                    self.phase_elapsed = 0.0;
                    self.phase_duration = 1.6 + rng.f64() * 2.0;
                }
            }
        }
    }

    /// Trigger a happy celebratory leap & golden sparkle burst when the user clicks Si Kodock!
    /// Returns `true` if Frog Blessing (+15% Luck) is off cooldown and should be granted.
    pub fn on_pet(&mut self, promenade_w: u32) -> bool {
        let min_x = 18.0f64;
        let max_x = ((promenade_w as f64) - 30.0).max(min_x + 16.0);
        let dir = if self.facing_right { 1.0 } else { -1.0 };
        self.jump_start_x = self.x;
        self.jump_target_x = (self.x + dir * 32.0).clamp(min_x, max_x);
        self.jump_arc_h = 20.0;
        self.phase = TaskbarFrogPhase::Jumping;
        self.phase_elapsed = 0.0;
        self.phase_duration = 0.44;
        self.sparkle_timer = 1.4;
        if self.blessing_cooldown <= 0.0 {
            self.blessing_cooldown = 18.0;
            true
        } else {
            false
        }
    }

    /// Returns `(x, y, frame_idx, flip_x)` inside the `promenade_w x promenade_h` framebuffer.
    /// Note: `fx_frog` sprite faces RIGHT by default (`flip_x = false`).
    pub fn render_pose(&self, promenade_h: i32) -> (i32, i32, usize, bool) {
        let base_y = promenade_h - 15;
        let y = (base_y as f64 - self.y_lift).round() as i32;
        let frame = match self.phase {
            TaskbarFrogPhase::Sitting | TaskbarFrogPhase::Sleeping => {
                let croak = (self.phase_elapsed >= 0.55 && self.phase_elapsed < 0.95)
                    || (self.phase_elapsed >= 1.55 && self.phase_elapsed < 1.90);
                if croak {
                    1
                } else {
                    0
                }
            }
            TaskbarFrogPhase::Crouching | TaskbarFrogPhase::Landing => 2,
            TaskbarFrogPhase::Jumping => {
                let u = (self.phase_elapsed / self.phase_duration.max(0.05)).clamp(0.0, 1.0);
                if u < 0.48 {
                    3
                } else {
                    4
                }
            }
        };
        (self.x.round() as i32, y, frame, !self.facing_right)
    }
}

/// Compute the Mini Wooden Deck left-X coordinate inside the Bottom Full-Taskbar Promenade,
/// aligned to `dock_ratio` so hovering the deck seamlessly expands into the 180x90 diorama
/// at the exact same screen horizontal position!
pub fn bottom_deck_anchor_x(promenade_w: u32, dock_ratio: f32) -> i32 {
    let pw = promenade_w as i32;
    let r = dock_ratio.clamp(0.05, 0.95);
    // Keep bobber/reeds on left (26px) and lush trees + timer on right (114px) safely inside screen
    let min_deck_x = 26;
    let max_deck_x = (pw - 116).max(min_deck_x);
    let target_cx = ((pw as f32) * r).round() as i32;
    // Deck center is roughly deck_x + 27
    (target_cx - 27).clamp(min_deck_x, max_deck_x)
}

/// Logical `(x, y, w, h)` hover-to-reveal zone covering the Bottom Promenade Mini-Dock Grove
/// (wooden pier + Angler + trees + timer). Hovering outside this zone (empty taskbar or frog)
/// will NOT pop open the 180x90 diorama!
pub fn bottom_deck_hover_rect(promenade_w: u32, dock_ratio: f32) -> (i32, i32, i32, i32) {
    let deck_x = bottom_deck_anchor_x(promenade_w, dock_ratio);
    let x = (deck_x - 24).max(0);
    let max_w = (promenade_w as i32 - x).max(16);
    let w = 138.min(max_w);
    (x, 0, w, BOTTOM_PROMENADE_H as i32)
}

#[derive(Debug, Clone)]
pub struct DockState {
    /// `0.0` = collapsed compact notch/tab/promenade, `1.0` = full 180x90 (or bay) diorama revealed.
    pub reveal: f64,
    /// `0.0` = compact idle notch, `1.0` = expanded live catch/bite micro-activity pill.
    pub activity_morph: f64,
    pub hover_intent_timer: f64,
    pub leave_grace_timer: f64,
    pub dragging: bool,
    pub drag_preview_edge: Option<DockEdge>,
    pub catch_toast: Option<NotchCatchToast>,
    pub snap_slide: Option<SnapSlide>,
    /// Logical width of the full-monitor Bottom Taskbar Promenade (`work_area.width() / scale`).
    pub promenade_logical_w: u32,
    /// Full-width autonomous hopping frog on the Bottom Taskbar Promenade.
    pub taskbar_frog: TaskbarFrogState,
}

impl Default for DockState {
    fn default() -> Self {
        Self {
            // Start revealed briefly on launch so user sees Codock before it gently tucks in!
            reveal: 1.0,
            activity_morph: 0.0,
            hover_intent_timer: 0.0,
            leave_grace_timer: 1.4,
            dragging: false,
            drag_preview_edge: None,
            catch_toast: None,
            snap_slide: None,
            promenade_logical_w: BOTTOM_PROMENADE_DEFAULT_W,
            taskbar_frog: TaskbarFrogState::default(),
        }
    }
}

#[inline]
pub fn ease_out_cubic(t: f64) -> f64 {
    let inv = 1.0 - t.clamp(0.0, 1.0);
    1.0 - inv * inv * inv
}

#[inline]
pub fn ease_in_out_cubic(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

#[inline]
pub fn lerp_u32(a: u32, b: u32, t: f64) -> u32 {
    let t = t.clamp(0.0, 1.0);
    ((a as f64) + ((b as f64) - (a as f64)) * t).round().max(1.0) as u32
}

/// Detect which screen edge Codock should magnetically snap to based on dropped window rect.
pub fn detect_drop_edge(wx: i32, wy: i32, ww: i32, wh: i32, work: WorkArea) -> DockEdge {
    let d_top = (wy - work.top).max(0);
    let d_bottom = (work.bottom - (wy + wh)).max(0);
    let d_left = (wx - work.left).max(0);
    let d_right = (work.right - (wx + ww)).max(0);

    let mut best_edge = DockEdge::Floating;
    let mut best_dist = SNAP_THRESHOLD_PX + 1;

    // Slight tie-breaker preference order: Top, Bottom, Right, Left
    for (edge, dist) in [
        (DockEdge::Top, d_top),
        (DockEdge::Bottom, d_bottom),
        (DockEdge::Right, d_right),
        (DockEdge::Left, d_left),
    ] {
        if dist <= SNAP_THRESHOLD_PX && dist < best_dist {
            best_dist = dist;
            best_edge = edge;
        }
    }

    best_edge
}

/// Compute normalized `0.0..=1.0` position ratio along a docked edge from the widget center.
pub fn compute_dock_ratio(
    edge: DockEdge,
    wx: i32,
    wy: i32,
    ww: i32,
    wh: i32,
    work: WorkArea,
) -> f32 {
    match edge {
        DockEdge::Top | DockEdge::Bottom => {
            let cx = wx + ww / 2;
            let raw = (cx - work.left) as f32 / (work.width() as f32);
            raw.clamp(0.05, 0.95)
        }
        DockEdge::Left | DockEdge::Right => {
            let cy = wy + wh / 2;
            let raw = (cy - work.top) as f32 / (work.height() as f32);
            raw.clamp(0.08, 0.92)
        }
        DockEdge::Floating => 0.92,
    }
}

/// Compute exact screen `(x, y)` for a window of size `(ww, wh)` anchored to `edge` at `ratio`.
/// Enforces screen bounds clamping and Top-Right caption-button safety margin.
pub fn compute_window_pos_for_edge(
    edge: DockEdge,
    ratio: f32,
    ww: i32,
    wh: i32,
    work: WorkArea,
) -> (i32, i32) {
    let r = ratio.clamp(0.0, 1.0);
    match edge {
        DockEdge::Top => {
            let max_x = (work.right - ww - TOP_RIGHT_SAFE_MARGIN_PX)
                .max(work.left)
                .min((work.right - ww).max(work.left));
            let target_cx = work.left + ((work.width() as f32) * r).round() as i32;
            let x = (target_cx - ww / 2).clamp(work.left, max_x);
            (x, work.top)
        }
        DockEdge::Bottom => {
            let max_x = (work.right - ww).max(work.left);
            let target_cx = work.left + ((work.width() as f32) * r).round() as i32;
            let x = (target_cx - ww / 2).clamp(work.left, max_x);
            (x, work.bottom - wh)
        }
        DockEdge::Left => {
            let max_y = (work.bottom - wh).max(work.top);
            let target_cy = work.top + ((work.height() as f32) * r).round() as i32;
            let y = (target_cy - wh / 2).clamp(work.top, max_y);
            (work.left, y)
        }
        DockEdge::Right => {
            let max_y = (work.bottom - wh).max(work.top);
            let target_cy = work.top + ((work.height() as f32) * r).round() as i32;
            let y = (target_cy - wh / 2).clamp(work.top, max_y);
            (work.right - ww, y)
        }
        DockEdge::Floating => {
            let max_x = (work.right - ww).max(work.left);
            let max_y = (work.bottom - wh).max(work.top);
            (max_x, max_y)
        }
    }
}

impl DockState {
    pub fn show_catch_toast(
        &mut self,
        sprite_id: String,
        title: String,
        subtitle: String,
        rarity: String,
        grade: u8,
        perfect_hook: bool,
    ) {
        self.catch_toast = Some(NotchCatchToast {
            sprite_id,
            title,
            subtitle,
            rarity,
            grade,
            perfect_hook,
            timer: CATCH_TOAST_SECS,
            duration: CATCH_TOAST_SECS,
        });
    }

    pub fn should_auto_hide(&self, edge: DockEdge, auto_hide_enabled: bool, ui_mode: UiMode) -> bool {
        edge.is_docked() && auto_hide_enabled && ui_mode == UiMode::Minimized && !self.dragging
    }

    pub fn is_bottom_promenade_active(
        &self,
        edge: DockEdge,
        auto_hide_enabled: bool,
        ui_mode: UiMode,
    ) -> bool {
        edge == DockEdge::Bottom
            && self.should_auto_hide(edge, auto_hide_enabled, ui_mode)
            && self.reveal <= 0.001
    }

    pub fn set_promenade_width_from_work(&mut self, work_width_px: i32, scale: u32) {
        let s = scale.clamp(1, 3) as i32;
        let logical = (work_width_px / s).max(MIN_W as i32) as u32;
        self.promenade_logical_w = logical.clamp(MIN_W, BOTTOM_PROMENADE_MAX_W);
    }

    pub fn has_live_activity(&self, is_biting: bool, meeting_stealth: bool) -> bool {
        if meeting_stealth {
            return false;
        }
        is_biting || self.catch_toast.is_some()
    }

    /// Force immediate full reveal (used for click-to-reveal, dragging, or resetting).
    pub fn force_reveal(&mut self) {
        self.reveal = 1.0;
        self.hover_intent_timer = 0.0;
        self.leave_grace_timer = LEAVE_GRACE_SECS;
    }

    /// Force immediate collapsed state (used in preview dumps & tests).
    pub fn force_collapse(&mut self) {
        self.reveal = 0.0;
        self.hover_intent_timer = 0.0;
        self.leave_grace_timer = 0.0;
    }

    /// Advance all notch/dock animations deterministically by `dt` seconds.
    #[allow(clippy::too_many_arguments)]
    pub fn tick(
        &mut self,
        dt: f64,
        edge: DockEdge,
        auto_hide_enabled: bool,
        ui_mode: UiMode,
        hovered: bool,
        is_biting: bool,
        meeting_stealth: bool,
        is_night: bool,
        fast_demo: bool,
        rng: &mut fastrand::Rng,
    ) {
        if let Some(toast) = &mut self.catch_toast {
            toast.timer -= dt;
            if toast.timer <= 0.0 {
                self.catch_toast = None;
            }
        }

        if let Some(slide) = &mut self.snap_slide {
            slide.elapsed += dt;
            if slide.is_done() {
                self.snap_slide = None;
            }
        }

        if !self.should_auto_hide(edge, auto_hide_enabled, ui_mode) {
            self.reveal = 1.0;
            self.activity_morph = 0.0;
            self.hover_intent_timer = 0.0;
            self.leave_grace_timer = LEAVE_GRACE_SECS;
            return;
        }

        // Hover intent + reveal / leave grace + auto-hide state machine
        if hovered {
            self.leave_grace_timer = LEAVE_GRACE_SECS;
            if self.reveal < 0.05 {
                self.hover_intent_timer += dt;
                if self.hover_intent_timer >= HOVER_INTENT_SECS {
                    self.reveal = (self.reveal + dt / REVEAL_OPEN_SECS).min(1.0);
                }
            } else {
                self.hover_intent_timer = HOVER_INTENT_SECS;
                self.reveal = (self.reveal + dt / REVEAL_OPEN_SECS).min(1.0);
            }
        } else {
            self.hover_intent_timer = 0.0;
            if self.reveal > 0.0 {
                if self.leave_grace_timer > 0.0 {
                    self.leave_grace_timer = (self.leave_grace_timer - dt).max(0.0);
                } else {
                    self.reveal = (self.reveal - dt / REVEAL_CLOSE_SECS).max(0.0);
                }
            }
        }

        // Tick full-width taskbar frog when collapsed on Bottom Edge
        if edge == DockEdge::Bottom && self.reveal <= 0.001 && !meeting_stealth {
            let pw = self.promenade_logical_w.clamp(MIN_W, BOTTOM_PROMENADE_MAX_W);
            self.taskbar_frog.tick(dt, pw, is_night, fast_demo, rng);
        }

        // Live Dynamic Island morph when collapsed and a Catch or Bite occurs (Top / Left / Right)
        let want_activity = edge != DockEdge::Bottom
            && self.reveal < 0.15
            && self.has_live_activity(is_biting, meeting_stealth);
        if want_activity {
            self.activity_morph = (self.activity_morph + dt / MORPH_OPEN_SECS).min(1.0);
        } else {
            self.activity_morph = (self.activity_morph - dt / MORPH_CLOSE_SECS).max(0.0);
        }
    }

    /// Returns `true` whenever a reveal/collapse, leave-grace, hover-intent, morph, or snap slide
    /// needs high-frequency (64 Hz) frame pacing so transitions never drop to idle 15 FPS.
    pub fn is_animating(&self, hovered: bool) -> bool {
        let mid_reveal = self.reveal > 0.001 && self.reveal < 0.999;
        let mid_morph = self.activity_morph > 0.001 && self.activity_morph < 0.999;
        let want_open = hovered && self.reveal < 0.999;
        let want_close = !hovered && self.reveal > 0.001;
        mid_reveal || mid_morph || want_open || want_close || self.snap_slide.is_some()
    }

    /// Compute the exact visible `(width, height)` of the sliding diorama or morphing notch
    /// inside the stage framebuffer (default `180x90` peek).
    #[allow(dead_code)]
    pub fn visible_logical_size(
        &self,
        edge: DockEdge,
        auto_hide_enabled: bool,
        ui_mode: UiMode,
        is_biting: bool,
        meeting_stealth: bool,
    ) -> (u32, u32) {
        self.visible_logical_size_for_peek(
            edge,
            auto_hide_enabled,
            ui_mode,
            is_biting,
            meeting_stealth,
            MIN_W,
            MIN_H,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn visible_logical_size_for_peek(
        &self,
        edge: DockEdge,
        auto_hide_enabled: bool,
        ui_mode: UiMode,
        is_biting: bool,
        meeting_stealth: bool,
        peek_w: u32,
        peek_h: u32,
    ) -> (u32, u32) {
        if ui_mode == UiMode::Expanded {
            return (EXP_W, EXP_H);
        }
        if ui_mode.is_popover() {
            return (POPOVER_W, POPOVER_H);
        }
        if !edge.is_docked() || !auto_hide_enabled || self.dragging {
            return (peek_w, peek_h);
        }

        if edge == DockEdge::Bottom {
            if self.reveal <= 0.001 {
                let pw = self.promenade_logical_w.clamp(MIN_W, BOTTOM_PROMENADE_MAX_W);
                return (pw, BOTTOM_PROMENADE_H);
            }
            let r = ease_in_out_cubic(self.reveal);
            let h = lerp_u32(BOTTOM_PROMENADE_H, peek_h, r);
            return (peek_w, h);
        }

        let bay_w = peek_w + 4;
        let bay_h = peek_h + 4;
        let (idle_w, idle_h, act_w, act_h, full_w, full_h) = if edge.is_vertical() {
            let (aw, ah) = if self.catch_toast.is_some() && !meeting_stealth {
                (NOTCH_V_CATCH_W, NOTCH_V_CATCH_H)
            } else if is_biting && !meeting_stealth {
                (NOTCH_V_BITE_W, NOTCH_V_BITE_H)
            } else {
                (NOTCH_V_CATCH_W, NOTCH_V_CATCH_H)
            };
            (NOTCH_V_IDLE_W, NOTCH_V_IDLE_H, aw, ah, bay_w, bay_h)
        } else {
            let (aw, ah) = if self.catch_toast.is_some() && !meeting_stealth {
                (NOTCH_TOP_CATCH_W, NOTCH_TOP_CATCH_H)
            } else if is_biting && !meeting_stealth {
                (NOTCH_TOP_BITE_W, NOTCH_TOP_BITE_H)
            } else {
                (NOTCH_TOP_CATCH_W, NOTCH_TOP_CATCH_H)
            };
            (NOTCH_TOP_IDLE_W, NOTCH_TOP_IDLE_H, aw, ah, bay_w, bay_h)
        };

        let m = ease_out_cubic(self.activity_morph);
        let base_w = lerp_u32(idle_w, act_w, m);
        let base_h = lerp_u32(idle_h, act_h, m);

        let r = ease_in_out_cubic(self.reveal);
        let w = lerp_u32(base_w, full_w, r);
        let h = lerp_u32(base_h, full_h, r);
        (w, h)
    }

    /// Compute the Win32 layered window & framebuffer stage `(width, height)`.
    #[allow(dead_code)]
    pub fn active_logical_size(
        &self,
        edge: DockEdge,
        auto_hide_enabled: bool,
        ui_mode: UiMode,
        is_biting: bool,
        meeting_stealth: bool,
    ) -> (u32, u32) {
        self.active_logical_size_for_peek(
            edge,
            auto_hide_enabled,
            ui_mode,
            is_biting,
            meeting_stealth,
            MIN_W,
            MIN_H,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn active_logical_size_for_peek(
        &self,
        edge: DockEdge,
        auto_hide_enabled: bool,
        ui_mode: UiMode,
        is_biting: bool,
        meeting_stealth: bool,
        peek_w: u32,
        peek_h: u32,
    ) -> (u32, u32) {
        if ui_mode == UiMode::Expanded {
            return (EXP_W, EXP_H);
        }
        if ui_mode.is_popover() {
            return (POPOVER_W, POPOVER_H);
        }
        if !edge.is_docked() || !auto_hide_enabled || self.dragging {
            return (peek_w, peek_h);
        }

        if self.reveal > 0.001 {
            return if edge == DockEdge::Bottom {
                (peek_w, peek_h)
            } else {
                (peek_w + 4, peek_h + 4)
            };
        }

        let _ = (is_biting, meeting_stealth);
        if edge == DockEdge::Bottom {
            let pw = self.promenade_logical_w.clamp(MIN_W, BOTTOM_PROMENADE_MAX_W);
            return (pw, BOTTOM_PROMENADE_H);
        }

        if self.activity_morph > 0.001 {
            return if edge.is_vertical() {
                (NOTCH_V_CATCH_W, NOTCH_V_IDLE_H)
            } else {
                (NOTCH_TOP_CATCH_W, NOTCH_TOP_CATCH_H)
            };
        }

        if edge.is_vertical() {
            (NOTCH_V_IDLE_W, NOTCH_V_IDLE_H)
        } else {
            (NOTCH_TOP_IDLE_W, NOTCH_TOP_IDLE_H)
        }
    }
}
