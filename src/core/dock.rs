use serde::{Deserialize, Serialize};

use crate::core::state::UiMode;
use crate::renderer::scene::{MIN_H, MIN_W};
use crate::renderer::ui::{EXP_H, EXP_W};

/// Logical pixel dimensions for the compact multi-edge Notch / Tab states.
pub const NOTCH_H_IDLE_W: u32 = 88;
pub const NOTCH_H_IDLE_H: u32 = 16;
pub const NOTCH_H_BITE_W: u32 = 114;
pub const NOTCH_H_BITE_H: u32 = 18;
pub const NOTCH_H_CATCH_W: u32 = 156;
pub const NOTCH_H_CATCH_H: u32 = 24;

pub const NOTCH_V_IDLE_W: u32 = 22;
pub const NOTCH_V_IDLE_H: u32 = 56;
pub const NOTCH_V_BITE_W: u32 = 114;
pub const NOTCH_V_BITE_H: u32 = 20;
pub const NOTCH_V_CATCH_W: u32 = 152;
pub const NOTCH_V_CATCH_H: u32 = 26;

/// Wooden bay dimensions cradling the 180x90 diorama on Top / Left / Right edges.
pub const BAY_W: u32 = MIN_W + 4; // 184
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

#[derive(Debug, Clone)]
pub struct DockState {
    /// `0.0` = collapsed compact pill/tab, `1.0` = full 180x90 (or bay) diorama revealed.
    pub reveal: f64,
    /// `0.0` = compact idle pill, `1.0` = expanded live catch/bite micro-activity pill.
    pub activity_morph: f64,
    pub hover_intent_timer: f64,
    pub leave_grace_timer: f64,
    pub dragging: bool,
    pub drag_preview_edge: Option<DockEdge>,
    pub catch_toast: Option<NotchCatchToast>,
    pub snap_slide: Option<SnapSlide>,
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

        // Live Dynamic Island morph when collapsed and a Catch or Bite occurs
        let want_activity = self.reveal < 0.15 && self.has_live_activity(is_biting, meeting_stealth);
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

    /// Compute the exact visible `(width, height)` of the sliding diorama or morphing pill
    /// inside the stage framebuffer.
    pub fn visible_logical_size(
        &self,
        edge: DockEdge,
        auto_hide_enabled: bool,
        ui_mode: UiMode,
        is_biting: bool,
        meeting_stealth: bool,
    ) -> (u32, u32) {
        if ui_mode == UiMode::Expanded {
            return (EXP_W, EXP_H);
        }
        if !edge.is_docked() || !auto_hide_enabled || self.dragging {
            return (MIN_W, MIN_H);
        }

        let (idle_w, idle_h, act_w, act_h, full_w, full_h) = if edge.is_vertical() {
            let (aw, ah) = if self.catch_toast.is_some() && !meeting_stealth {
                (NOTCH_V_CATCH_W, NOTCH_V_CATCH_H)
            } else if is_biting && !meeting_stealth {
                (NOTCH_V_BITE_W, NOTCH_V_BITE_H)
            } else {
                (NOTCH_V_CATCH_W, NOTCH_V_CATCH_H)
            };
            (NOTCH_V_IDLE_W, NOTCH_V_IDLE_H, aw, ah, BAY_W, BAY_H)
        } else {
            let (aw, ah) = if self.catch_toast.is_some() && !meeting_stealth {
                (NOTCH_H_CATCH_W, NOTCH_H_CATCH_H)
            } else if is_biting && !meeting_stealth {
                (NOTCH_H_BITE_W, NOTCH_H_BITE_H)
            } else {
                (NOTCH_H_CATCH_W, NOTCH_H_CATCH_H)
            };
            let (fw, fh) = if edge == DockEdge::Bottom {
                (MIN_W, MIN_H)
            } else {
                (BAY_W, BAY_H)
            };
            (NOTCH_H_IDLE_W, NOTCH_H_IDLE_H, aw, ah, fw, fh)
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
    /// Keeps the stage size CONSTANT throughout reveal/hide and activity morph transitions
    /// so Windows never reallocates GDI DIBs or stalls DWM during 60+ FPS animations!
    pub fn active_logical_size(
        &self,
        edge: DockEdge,
        auto_hide_enabled: bool,
        ui_mode: UiMode,
        is_biting: bool,
        meeting_stealth: bool,
    ) -> (u32, u32) {
        if ui_mode == UiMode::Expanded {
            return (EXP_W, EXP_H);
        }
        if !edge.is_docked() || !auto_hide_enabled || self.dragging {
            return (MIN_W, MIN_H);
        }

        // During reveal/open/collapse (`reveal > 0`), hold the full transparent stage fixed!
        if self.reveal > 0.001 {
            return if edge == DockEdge::Bottom {
                (MIN_W, MIN_H)
            } else {
                (BAY_W, BAY_H)
            };
        }

        // Fully collapsed (`reveal == 0`):
        // Hold a fixed activity stage while morphing Catch/Bite so morphing has zero DIB reallocs too.
        if self.activity_morph > 0.001 {
            return if edge.is_vertical() {
                (NOTCH_V_CATCH_W, NOTCH_V_IDLE_H)
            } else {
                (NOTCH_H_CATCH_W, NOTCH_H_CATCH_H)
            };
        }

        // Settled idle collapsed pill -> minimal compact footprint
        let _ = (is_biting, meeting_stealth);
        if edge.is_vertical() {
            (NOTCH_V_IDLE_W, NOTCH_V_IDLE_H)
        } else {
            (NOTCH_H_IDLE_W, NOTCH_H_IDLE_H)
        }
    }
}
