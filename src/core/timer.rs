use crate::core::config::GameConfig;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerMode {
    Pomodoro,
    DeepWork,
    Custom,
    Stopwatch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerPhase {
    Focus,
    Break,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimerEvent {
    FocusSessionCompleted {
        bonus_coins: u32,
        completed_minutes: u32,
        linked_event_id: Option<String>,
    },
    BreakCompleted,
    FocusMinuteTicked,
}

#[derive(Debug, Clone)]
pub struct FocusTimer {
    pub mode: TimerMode,
    pub phase: TimerPhase,
    pub running: bool,
    pub remaining_secs: f64,
    pub elapsed_secs: f64,
    pub session_focus_secs: f64,
    minute_accum_secs: f64,
    pub fast_demo: bool,
    pub focus_minutes: u32,
    pub break_minutes: u32,
    pub custom_focus_minutes: u32,
    pub custom_break_minutes: u32,
    /// Optional custom duration (in seconds) when focus session is linked to a Calendar Focus Block.
    pub custom_duration_secs: Option<f64>,
    pub linked_event_id: Option<String>,
    pub linked_event_title: Option<String>,
}

impl FocusTimer {
    pub fn new(focus_minutes: u32, break_minutes: u32, fast_demo: bool, cfg: &GameConfig) -> Self {
        let mut t = Self {
            mode: TimerMode::Pomodoro,
            phase: TimerPhase::Focus,
            running: false,
            remaining_secs: 0.0,
            elapsed_secs: 0.0,
            session_focus_secs: 0.0,
            minute_accum_secs: 0.0,
            fast_demo,
            focus_minutes: focus_minutes.max(1),
            break_minutes: break_minutes.max(1),
            custom_focus_minutes: 35,
            custom_break_minutes: 5,
            custom_duration_secs: None,
            linked_event_id: None,
            linked_event_title: None,
        };
        t.reset_phase_duration(cfg);
        t
    }

    pub fn phase_duration_secs(&self, cfg: &GameConfig) -> f64 {
        if self.phase == TimerPhase::Focus {
            if let Some(custom) = self.custom_duration_secs {
                return custom.max(10.0);
            }
        }
        if self.fast_demo {
            return match self.phase {
                TimerPhase::Focus => cfg.fast_demo_focus_secs as f64,
                TimerPhase::Break => cfg.fast_demo_break_secs as f64,
            };
        }
        match self.mode {
            TimerMode::Pomodoro => match self.phase {
                TimerPhase::Focus => (self.focus_minutes as f64) * 60.0,
                TimerPhase::Break => (self.break_minutes as f64) * 60.0,
            },
            TimerMode::DeepWork => match self.phase {
                TimerPhase::Focus => 50.0 * 60.0,
                TimerPhase::Break => 10.0 * 60.0,
            },
            TimerMode::Custom => match self.phase {
                TimerPhase::Focus => (self.custom_focus_minutes.clamp(10, 120) as f64) * 60.0,
                TimerPhase::Break => (self.custom_break_minutes.clamp(5, 30) as f64) * 60.0,
            },
            TimerMode::Stopwatch => 0.0,
        }
    }

    pub fn reset_phase_duration(&mut self, cfg: &GameConfig) {
        self.remaining_secs = self.phase_duration_secs(cfg);
        self.elapsed_secs = 0.0;
    }

    pub fn set_mode(&mut self, mode: TimerMode, cfg: &GameConfig) {
        self.mode = mode;
        self.phase = TimerPhase::Focus;
        self.running = false;
        self.session_focus_secs = 0.0;
        self.minute_accum_secs = 0.0;
        self.custom_duration_secs = None;
        self.linked_event_id = None;
        self.linked_event_title = None;
        self.reset_phase_duration(cfg);
    }

    /// Start a focus session sized to a Google Calendar event's remaining duration.
    pub fn start_calendar_focus(
        &mut self,
        duration_secs: f64,
        event_id: String,
        event_title: String,
        cfg: &GameConfig,
    ) {
        self.mode = TimerMode::DeepWork;
        self.phase = TimerPhase::Focus;
        self.session_focus_secs = 0.0;
        self.minute_accum_secs = 0.0;
        let clamped = if self.fast_demo {
            cfg.fast_demo_focus_secs as f64
        } else {
            duration_secs.clamp(60.0, 4.0 * 3600.0)
        };
        self.custom_duration_secs = Some(clamped);
        self.linked_event_id = Some(event_id);
        self.linked_event_title = Some(event_title);
        self.remaining_secs = clamped;
        self.elapsed_secs = 0.0;
        self.running = true;
    }

    pub fn toggle(&mut self) {
        self.running = !self.running;
    }

    pub fn reset(&mut self, cfg: &GameConfig) {
        self.running = false;
        self.phase = TimerPhase::Focus;
        self.session_focus_secs = 0.0;
        self.minute_accum_secs = 0.0;
        self.custom_duration_secs = None;
        self.linked_event_id = None;
        self.linked_event_title = None;
        self.reset_phase_duration(cfg);
    }

    pub fn is_actively_focusing(&self) -> bool {
        self.running && self.phase == TimerPhase::Focus
    }

    pub fn is_on_break(&self) -> bool {
        self.phase == TimerPhase::Break
    }

    /// Uninterrupted focus luck bonus: min(0.50, 0.01 * MinutesFocusedInSession).
    pub fn focus_luck_bonus(&self) -> f64 {
        let mins = self.session_focus_secs / 60.0;
        (0.01 * mins).min(0.50)
    }

    /// Progress in [0.0, 1.0] for the 4px bottom focus progress bar.
    pub fn progress_ratio(&self, cfg: &GameConfig) -> f64 {
        match self.mode {
            TimerMode::Stopwatch => ((self.elapsed_secs % 1800.0) / 1800.0).clamp(0.0, 1.0),
            TimerMode::Pomodoro | TimerMode::DeepWork | TimerMode::Custom => {
                let total = self.phase_duration_secs(cfg).max(1.0);
                (1.0 - (self.remaining_secs / total)).clamp(0.0, 1.0)
            }
        }
    }

    /// Formatted MM:SS readout for Peek mode and Expanded mode.
    pub fn display_clock(&self) -> String {
        let secs = match self.mode {
            TimerMode::Stopwatch => self.elapsed_secs.floor() as u32,
            TimerMode::Pomodoro | TimerMode::DeepWork | TimerMode::Custom => {
                self.remaining_secs.ceil().max(0.0) as u32
            }
        };
        let mins = secs / 60;
        let rem = secs % 60;
        format!("{:02}:{:02}", mins, rem)
    }

    /// Advance timer by `dt` seconds and return any state transition events.
    pub fn tick(&mut self, dt: f64, cfg: &GameConfig) -> Vec<TimerEvent> {
        let mut events = Vec::new();
        if !self.running || dt <= 0.0 {
            return events;
        }

        if self.phase == TimerPhase::Focus {
            self.session_focus_secs += dt;
            self.minute_accum_secs += dt;
            while self.minute_accum_secs >= 60.0 {
                self.minute_accum_secs -= 60.0;
                events.push(TimerEvent::FocusMinuteTicked);
            }
        }

        match self.mode {
            TimerMode::Stopwatch => {
                self.elapsed_secs += dt;
            }
            TimerMode::Pomodoro | TimerMode::DeepWork | TimerMode::Custom => {
                self.remaining_secs -= dt;
                if self.remaining_secs <= 0.0 {
                    match self.phase {
                        TimerPhase::Focus => {
                            let finished_event_id = self.linked_event_id.take();
                            let completed_minutes = ((self.session_focus_secs / 60.0).round() as u32).max(1);
                            self.linked_event_title = None;
                            self.custom_duration_secs = None;
                            self.phase = TimerPhase::Break;
                            self.session_focus_secs = 0.0;
                            self.reset_phase_duration(cfg);
                            events.push(TimerEvent::FocusSessionCompleted {
                                bonus_coins: cfg.session_completion_bonus_coins,
                                completed_minutes,
                                linked_event_id: finished_event_id,
                            });
                        }
                        TimerPhase::Break => {
                            self.phase = TimerPhase::Focus;
                            self.running = false;
                            self.reset_phase_duration(cfg);
                            events.push(TimerEvent::BreakCompleted);
                        }
                    }
                }
            }
        }
        events
    }
}
