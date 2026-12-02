//! Pure-Rust procedural stereo 44.1 kHz DSP cozy audio synthesizer & mixer.
//!
//! 100% original math-synthesized audio (zero third-party sound files, zero external
//! crates, zero per-sample heap allocations):
//! - Adaptive per-biome ambient soundscapes with smooth crossfading:
//!   - Cozy Riverbank: warm babbling river stream, droplets, daytime songbirds, night crickets
//!   - Bamboo Mist Gorge: silky cliff waterfall, bamboo grove breeze, zen shishi-odoshi bamboo knocks
//!   - Coral Cove: slow tropical ocean waves, airy surf foam, gentle underwater reef bubbles
//! - Dynamic weather layering (`CozyRain` lo-fi rain + surface drops, `Breezy` air rustle, `Misty` hush)
//! - Polyphonic cozy one-shot SFX (bobber plop, bite nudge, 1-3* kalimba catch chimes,
//!   Si Kodock ribbit, Pomodoro wind-chime chord, River Frenzy shimmer, sail whoosh, coin clink)
//! - Click-free exponential fade-in/out & Meeting Stealth auto-mute with soft `tanh` limiter.

use super::music::{CozyMusicEngine, MusicStation};
use crate::core::biome::BiomeId;
use crate::core::state::{TimeOfDay, WeatherKind};
use std::f32::consts::TAU;

pub const SAMPLE_RATE: u32 = 44_100;
const SR_F: f32 = SAMPLE_RATE as f32;
const MAX_VOICES: usize = 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SfxEvent {
    Cast,
    Bite,
    Catch { stars: u8, is_rare: bool },
    FrogRibbit,
    FocusComplete,
    BreakComplete,
    FrenzyStart,
    SailWhoosh,
    CoinClink,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudioSnapshot {
    pub enabled: bool,
    pub muted_by_stealth: bool,
    pub biome: BiomeId,
    pub weather: WeatherKind,
    pub time_of_day: TimeOfDay,
    pub ambient_volume: f32,
    pub sfx_volume: f32,
    pub is_frenzy: bool,
    /// Custom Cozy Soundscape Mixer layers (can be layered independently of diorama weather).
    pub mixer_rain: bool,
    pub mixer_campfire: bool,
    pub mixer_breeze: bool,
    /// Feature 24: Procedural Cozy Music & Extended Focus Mixer
    pub music_station: MusicStation,
    pub music_volume: f32,
    pub mixer_vinyl: bool,
    pub mixer_brown_noise: bool,
    pub mixer_thunder: bool,
    pub pomodoro_auto_mood: bool,
    pub is_break: bool,
}

impl Default for AudioSnapshot {
    fn default() -> Self {
        Self {
            enabled: false,
            muted_by_stealth: false,
            biome: BiomeId::CozyRiverbank,
            weather: WeatherKind::Sunny,
            time_of_day: TimeOfDay::Day,
            ambient_volume: 0.65,
            sfx_volume: 0.75,
            is_frenzy: false,
            mixer_rain: false,
            mixer_campfire: false,
            mixer_breeze: false,
            music_station: MusicStation::Off,
            music_volume: 0.70,
            mixer_vinyl: false,
            mixer_brown_noise: false,
            mixer_thunder: false,
            pomodoro_auto_mood: true,
            is_break: false,
        }
    }
}

impl AudioSnapshot {
    pub fn should_output(&self) -> bool {
        self.enabled
            && !self.muted_by_stealth
            && (self.ambient_volume > 0.001
                || self.sfx_volume > 0.001
                || (self.music_station.is_active() && self.music_volume > 0.001))
    }
}

/// Fast deterministic XorShift64 PRNG (zero syscalls, safe in audio loop).
#[derive(Clone)]
struct FastRng {
    state: u64,
}

impl FastRng {
    fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed },
        }
    }

    #[inline]
    fn next_u32(&mut self) -> u32 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        (x >> 32) as u32
    }

    /// Uniform in `[0.0, 1.0)`.
    #[inline]
    fn f32(&mut self) -> f32 {
        (self.next_u32() as f32) * (1.0 / 4_294_967_296.0)
    }

    /// Uniform in `[lo, hi]`.
    #[inline]
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.f32()
    }
}

/// Paul Kellet's refined 7-stage Pink Noise generator (warm natural 1/f spectrum).
#[derive(Clone, Default)]
struct PinkNoise {
    b0: f32,
    b1: f32,
    b2: f32,
    b3: f32,
    b4: f32,
    b5: f32,
    b6: f32,
}

impl PinkNoise {
    #[inline]
    fn next(&mut self, rng: &mut FastRng) -> f32 {
        let w = rng.f32() * 2.0 - 1.0;
        self.b0 = 0.99886 * self.b0 + w * 0.0555179;
        self.b1 = 0.99332 * self.b1 + w * 0.0750759;
        self.b2 = 0.96900 * self.b2 + w * 0.1538520;
        self.b3 = 0.86650 * self.b3 + w * 0.3104856;
        self.b4 = 0.55000 * self.b4 + w * 0.5329522;
        self.b5 = -0.7616 * self.b5 - w * 0.0168980;
        let pink =
            (self.b0 + self.b1 + self.b2 + self.b3 + self.b4 + self.b5 + self.b6 + w * 0.5362)
                * 0.11;
        self.b6 = w * 0.115926;
        pink
    }
}

#[derive(Clone)]
struct OnePoleLP {
    a: f32,
    y: f32,
}

impl OnePoleLP {
    fn new(cutoff_hz: f32) -> Self {
        let mut s = Self { a: 0.1, y: 0.0 };
        s.set_cutoff(cutoff_hz);
        s
    }

    #[inline]
    fn set_cutoff(&mut self, cutoff_hz: f32) {
        let c = cutoff_hz.clamp(20.0, SR_F * 0.45);
        self.a = 1.0 - (-TAU * c / SR_F).exp();
    }

    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        self.y += self.a * (x - self.y);
        self.y
    }
}

#[derive(Clone)]
struct OnePoleHP {
    lp: OnePoleLP,
}

impl OnePoleHP {
    fn new(cutoff_hz: f32) -> Self {
        Self {
            lp: OnePoleLP::new(cutoff_hz),
        }
    }

    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        x - self.lp.process(x)
    }
}

/// Constant-skirt resonant biquad bandpass filter for warm organic water/wind formants.
#[derive(Clone)]
struct BiquadBP {
    b0: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl BiquadBP {
    fn new(freq_hz: f32, q: f32) -> Self {
        let mut s = Self {
            b0: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
        };
        s.set_params(freq_hz, q);
        s
    }

    #[inline]
    fn set_params(&mut self, freq_hz: f32, q: f32) {
        let f = freq_hz.clamp(30.0, SR_F * 0.45);
        let w0 = TAU * f / SR_F;
        let alpha = w0.sin() / (2.0 * q.max(0.25));
        let a0 = 1.0 + alpha;
        self.b0 = alpha / a0;
        self.b2 = -alpha / a0;
        self.a1 = (-2.0 * w0.cos()) / a0;
        self.a2 = (1.0 - alpha) / a0;
    }

    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.b2 * self.x2 - self.a1 * self.y1 - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

#[derive(Clone, Copy)]
enum VoiceBus {
    Ambient,
    Sfx,
}

#[derive(Clone, Copy)]
enum VoiceKind {
    /// Upward-chirping bubble / water droplet bloop.
    WaterDrop { base_hz: f32, chirp_ratio: f32 },
    /// Warm wooden kalimba / marimba note.
    Kalimba { freq_hz: f32, decay: f32 },
    /// Hollow zen shishi-odoshi bamboo 'tok'.
    BambooKnock { base_hz: f32 },
    /// Distant warm sunlit songbird single syllable.
    BirdSyllable { f0: f32, f1: f32 },
    /// Si Kodock playful formant croak syllable.
    FrogCroak { f0: f32, f1: f32 },
    /// Gentle warm evening/night cricket pulse train.
    CricketChirp { freq_hz: f32 },
    /// Serene singing-bowl / wind-chime bell tone.
    WindChime { freq_hz: f32, decay: f32 },
    /// Soft coastal sail / breeze transition whoosh.
    SailWhoosh,
    /// Cozy campfire woody ember snap / crackle pop.
    CampfireCrackle { pitch_hz: f32 },
}

#[derive(Clone, Copy)]
struct Voice {
    active: bool,
    bus: VoiceBus,
    kind: VoiceKind,
    delay_samples: u32,
    pos_samples: u32,
    dur_samples: u32,
    phase: f32,
    gain_l: f32,
    gain_r: f32,
    filt_state: f32,
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            active: false,
            bus: VoiceBus::Sfx,
            kind: VoiceKind::SailWhoosh,
            delay_samples: 0,
            pos_samples: 0,
            dur_samples: 1,
            phase: 0.0,
            gain_l: 0.0,
            gain_r: 0.0,
            filt_state: 0.0,
        }
    }
}

#[inline]
fn stereo_pan_gains(amp: f32, pan: f32) -> (f32, f32) {
    let angle = (pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
    (amp * angle.cos(), amp * angle.sin())
}

pub struct CozySynth {
    snap: AudioSnapshot,
    rng: FastRng,
    sample_index: u64,

    // Smooth click-free gain & crossfade states
    master_gain: f32,
    ambient_gain: f32,
    sfx_gain: f32,
    music_gain: f32,
    river_gain: f32,
    bamboo_gain: f32,
    coral_gain: f32,
    maple_gain: f32,
    frostpine_gain: f32,
    rain_gain: f32,
    breeze_gain: f32,
    mist_gain: f32,
    campfire_gain: f32,
    vinyl_gain: f32,
    brown_gain: f32,
    thunder_gain: f32,

    // Feature 24: Procedural Cozy Music Engine + Extended Mixer DSP
    music: CozyMusicEngine,
    vinyl_lp_l: OnePoleLP,
    vinyl_lp_r: OnePoleLP,
    vinyl_pop_l: f32,
    vinyl_pop_r: f32,
    brown_acc_l: f32,
    brown_acc_r: f32,
    brown_lp_l: OnePoleLP,
    brown_lp_r: OnePoleLP,
    thunder_lp_l: OnePoleLP,
    thunder_lp_r: OnePoleLP,
    thunder_env: f32,
    t_thunder: f32,

    // Stereo pink noise generators
    pink_l: PinkNoise,
    pink_r: PinkNoise,

    // Biome 1: Cozy Riverbank filters
    rv_low_l: OnePoleLP,
    rv_low_r: OnePoleLP,
    rv_bab_l: BiquadBP,
    rv_bab_r: BiquadBP,

    // Biome 2: Bamboo Mist Gorge filters
    bm_wf_l: OnePoleLP,
    bm_wf_r: OnePoleLP,
    bm_wind_l: BiquadBP,
    bm_wind_r: BiquadBP,

    // Biome 3: Coral Cove wave filters
    cr_surf_l: OnePoleLP,
    cr_surf_r: OnePoleLP,
    cr_foam_lp_l: OnePoleLP,
    cr_foam_lp_r: OnePoleLP,
    cr_foam_hp_l: OnePoleHP,
    cr_foam_hp_r: OnePoleHP,

    // Weather filters (Cozy Rain & Breezy air)
    rain_lp_l: OnePoleLP,
    rain_lp_r: OnePoleLP,
    rain_hp_l: OnePoleHP,
    rain_hp_r: OnePoleHP,
    brz_bp_l: BiquadBP,
    brz_bp_r: BiquadBP,

    // Custom Mixer: Cozy Campfire hearth bed filters
    fire_lp_l: OnePoleLP,
    fire_lp_r: OnePoleLP,
    fire_bp_l: BiquadBP,
    fire_bp_r: BiquadBP,

    // Master gentle sub-rumble DC blocker
    out_hp_l: OnePoleHP,
    out_hp_r: OnePoleHP,

    // Stochastic ambient event timers (in seconds)
    t_droplet: f32,
    t_bird_or_cricket: f32,
    t_bamboo_knock: f32,
    t_reef_bubble: f32,
    t_raindrop: f32,
    t_crackle: f32,
    t_maple_chime: f32,
    t_frost_bell: f32,

    // Polyphonic fixed-capacity voice pool
    voices: [Voice; MAX_VOICES],
}

impl CozySynth {
    pub fn new(initial: AudioSnapshot) -> Self {
        let mut s = Self {
            snap: initial,
            rng: FastRng::new(0xC0D0_CCAF_E420_1337),
            sample_index: 0,
            master_gain: 0.0,
            ambient_gain: initial.ambient_volume.clamp(0.0, 1.0),
            sfx_gain: initial.sfx_volume.clamp(0.0, 1.0),
            music_gain: initial.music_volume.clamp(0.0, 1.0),
            river_gain: if initial.biome == BiomeId::CozyRiverbank { 1.0 } else { 0.0 },
            bamboo_gain: if initial.biome == BiomeId::BambooMistGorge { 1.0 } else { 0.0 },
            coral_gain: if initial.biome == BiomeId::CoralCove { 1.0 } else { 0.0 },
            maple_gain: if initial.biome == BiomeId::MapleVale { 1.0 } else { 0.0 },
            frostpine_gain: if initial.biome == BiomeId::FrostpineValley { 1.0 } else { 0.0 },
            rain_gain: if initial.weather == WeatherKind::CozyRain || initial.mixer_rain {
                1.0
            } else {
                0.0
            },
            breeze_gain: if initial.weather == WeatherKind::Breezy || initial.mixer_breeze {
                1.0
            } else {
                0.0
            },
            mist_gain: if initial.weather == WeatherKind::Misty { 1.0 } else { 0.0 },
            campfire_gain: if initial.mixer_campfire { 1.0 } else { 0.0 },
            vinyl_gain: if initial.mixer_vinyl { 1.0 } else { 0.0 },
            brown_gain: if initial.mixer_brown_noise { 1.0 } else { 0.0 },
            thunder_gain: if initial.mixer_thunder { 1.0 } else { 0.0 },
            music: CozyMusicEngine::new(),
            vinyl_lp_l: OnePoleLP::new(3400.0),
            vinyl_lp_r: OnePoleLP::new(3250.0),
            vinyl_pop_l: 0.0,
            vinyl_pop_r: 0.0,
            brown_acc_l: 0.0,
            brown_acc_r: 0.0,
            brown_lp_l: OnePoleLP::new(420.0),
            brown_lp_r: OnePoleLP::new(410.0),
            thunder_lp_l: OnePoleLP::new(105.0),
            thunder_lp_r: OnePoleLP::new(98.0),
            thunder_env: 0.0,
            t_thunder: 3.5,
            pink_l: PinkNoise::default(),
            pink_r: PinkNoise::default(),
            rv_low_l: OnePoleLP::new(210.0),
            rv_low_r: OnePoleLP::new(210.0),
            rv_bab_l: BiquadBP::new(720.0, 1.35),
            rv_bab_r: BiquadBP::new(760.0, 1.35),
            bm_wf_l: OnePoleLP::new(520.0),
            bm_wf_r: OnePoleLP::new(490.0),
            bm_wind_l: BiquadBP::new(520.0, 2.1),
            bm_wind_r: BiquadBP::new(580.0, 2.1),
            cr_surf_l: OnePoleLP::new(240.0),
            cr_surf_r: OnePoleLP::new(240.0),
            cr_foam_lp_l: OnePoleLP::new(1150.0),
            cr_foam_lp_r: OnePoleLP::new(1150.0),
            cr_foam_hp_l: OnePoleHP::new(340.0),
            cr_foam_hp_r: OnePoleHP::new(340.0),
            rain_lp_l: OnePoleLP::new(1850.0),
            rain_lp_r: OnePoleLP::new(1780.0),
            rain_hp_l: OnePoleHP::new(180.0),
            rain_hp_r: OnePoleHP::new(180.0),
            brz_bp_l: BiquadBP::new(1050.0, 1.8),
            brz_bp_r: BiquadBP::new(1120.0, 1.8),
            fire_lp_l: OnePoleLP::new(155.0),
            fire_lp_r: OnePoleLP::new(145.0),
            fire_bp_l: BiquadBP::new(620.0, 1.4),
            fire_bp_r: BiquadBP::new(690.0, 1.4),
            out_hp_l: OnePoleHP::new(42.0),
            out_hp_r: OnePoleHP::new(42.0),
            t_droplet: 0.45,
            t_bird_or_cricket: 1.8,
            t_bamboo_knock: 2.2,
            t_reef_bubble: 1.1,
            t_raindrop: 0.08,
            t_crackle: 0.14,
            t_maple_chime: 4.5,
            t_frost_bell: 3.5,
            voices: [Voice::default(); MAX_VOICES],
        };
        // Warm up pink noise filters slightly to avoid initial startup transient
        for _ in 0..64 {
            let _ = s.pink_l.next(&mut s.rng);
            let _ = s.pink_r.next(&mut s.rng);
        }
        s
    }

    pub fn update_snapshot(&mut self, snap: AudioSnapshot) {
        self.snap = snap;
    }

    pub fn is_effectively_silent(&self) -> bool {
        !self.snap.should_output()
            && self.master_gain < 0.0005
            && !self.voices.iter().any(|v| v.active)
    }

    fn spawn_voice(
        &mut self,
        bus: VoiceBus,
        kind: VoiceKind,
        delay_sec: f32,
        dur_sec: f32,
        amp: f32,
        pan: f32,
    ) {
        let (gl, gr) = stereo_pan_gains(amp, pan);
        let new_v = Voice {
            active: true,
            bus,
            kind,
            delay_samples: (delay_sec.max(0.0) * SR_F) as u32,
            pos_samples: 0,
            dur_samples: ((dur_sec.max(0.01)) * SR_F) as u32,
            phase: 0.0,
            gain_l: gl,
            gain_r: gr,
            filt_state: 0.0,
        };
        if let Some(slot) = self.voices.iter_mut().find(|v| !v.active) {
            *slot = new_v;
            return;
        }
        // Voice stealing: prefer oldest Ambient voice before touching SFX
        if let Some(slot) = self
            .voices
            .iter_mut()
            .filter(|v| matches!(v.bus, VoiceBus::Ambient))
            .max_by_key(|v| v.pos_samples)
        {
            *slot = new_v;
            return;
        }
        if let Some(slot) = self.voices.iter_mut().max_by_key(|v| v.pos_samples) {
            *slot = new_v;
        }
    }

    pub fn trigger_sfx(&mut self, event: SfxEvent) {
        if !self.snap.enabled || self.snap.muted_by_stealth || self.snap.sfx_volume <= 0.001 {
            return;
        }
        match event {
            SfxEvent::Cast => {
                // Soft bobber plop!
                let pan = self.rng.range(-0.18, 0.18);
                self.spawn_voice(
                    VoiceBus::Sfx,
                    VoiceKind::WaterDrop {
                        base_hz: 285.0,
                        chirp_ratio: 1.05,
                    },
                    0.0,
                    0.105,
                    0.34,
                    pan,
                );
            }
            SfxEvent::Bite => {
                // Gentle 2-note warm kalimba nudge (E5 -> G5)
                self.spawn_voice(
                    VoiceBus::Sfx,
                    VoiceKind::Kalimba {
                        freq_hz: 659.25,
                        decay: 4.5,
                    },
                    0.0,
                    0.45,
                    0.22,
                    -0.12,
                );
                self.spawn_voice(
                    VoiceBus::Sfx,
                    VoiceKind::Kalimba {
                        freq_hz: 783.99,
                        decay: 4.0,
                    },
                    0.12,
                    0.55,
                    0.24,
                    0.12,
                );
            }
            SfxEvent::Catch { stars, is_rare } => {
                if stars >= 3 || is_rare {
                    // Sparkling 5-note cozy pentatonic kalimba arpeggio (C5-E5-G5-B5-D6)
                    let notes = [
                        (523.25f32, -0.30f32),
                        (659.25, -0.12),
                        (783.99, 0.06),
                        (987.77, 0.22),
                        (1174.66, 0.34),
                    ];
                    for (i, (hz, pan)) in notes.iter().enumerate() {
                        self.spawn_voice(
                            VoiceBus::Sfx,
                            VoiceKind::Kalimba {
                                freq_hz: *hz,
                                decay: 3.4,
                            },
                            i as f32 * 0.082,
                            0.90,
                            0.22,
                            *pan,
                        );
                    }
                } else if stars == 2 {
                    let notes = [(523.25f32, -0.20f32), (659.25, 0.0), (783.99, 0.22)];
                    for (i, (hz, pan)) in notes.iter().enumerate() {
                        self.spawn_voice(
                            VoiceBus::Sfx,
                            VoiceKind::Kalimba {
                                freq_hz: *hz,
                                decay: 3.8,
                            },
                            i as f32 * 0.085,
                            0.72,
                            0.21,
                            *pan,
                        );
                    }
                } else {
                    // Calm 2-note cozy catch chime (C5 -> G5)
                    self.spawn_voice(
                        VoiceBus::Sfx,
                        VoiceKind::Kalimba {
                            freq_hz: 523.25,
                            decay: 4.2,
                        },
                        0.0,
                        0.55,
                        0.19,
                        -0.14,
                    );
                    self.spawn_voice(
                        VoiceBus::Sfx,
                        VoiceKind::Kalimba {
                            freq_hz: 783.99,
                            decay: 3.8,
                        },
                        0.09,
                        0.65,
                        0.20,
                        0.14,
                    );
                }
            }
            SfxEvent::FrogRibbit => {
                // Playful Si Kodock dual 'rib-bit' croak
                let pan = self.rng.range(-0.30, 0.30);
                self.spawn_voice(
                    VoiceBus::Sfx,
                    VoiceKind::FrogCroak {
                        f0: 230.0,
                        f1: 390.0,
                    },
                    0.0,
                    0.085,
                    0.24,
                    pan,
                );
                self.spawn_voice(
                    VoiceBus::Sfx,
                    VoiceKind::FrogCroak {
                        f0: 260.0,
                        f1: 465.0,
                    },
                    0.125,
                    0.115,
                    0.25,
                    pan,
                );
            }
            SfxEvent::FocusComplete => {
                // Serene singing-bowl / wind-chime Fmaj7 bloom (F4-A4-C5-E5)
                let chord = [
                    (0.00f32, 349.23f32, -0.35f32),
                    (0.14, 440.00, 0.15),
                    (0.28, 523.25, -0.15),
                    (0.44, 659.25, 0.35),
                ];
                for (off, hz, pan) in chord {
                    self.spawn_voice(
                        VoiceBus::Sfx,
                        VoiceKind::WindChime {
                            freq_hz: hz,
                            decay: 1.45,
                        },
                        off,
                        2.45,
                        0.22,
                        pan,
                    );
                }
            }
            SfxEvent::BreakComplete => {
                // Gentle bright 2-note ready chime (G4 -> C5)
                self.spawn_voice(
                    VoiceBus::Sfx,
                    VoiceKind::WindChime {
                        freq_hz: 392.00,
                        decay: 2.0,
                    },
                    0.0,
                    1.4,
                    0.20,
                    -0.18,
                );
                self.spawn_voice(
                    VoiceBus::Sfx,
                    VoiceKind::WindChime {
                        freq_hz: 523.25,
                        decay: 1.8,
                    },
                    0.18,
                    1.6,
                    0.22,
                    0.18,
                );
            }
            SfxEvent::FrenzyStart => {
                // Sparkling golden school chime burst (G5-A5-C6-D6)
                let notes = [
                    (783.99f32, -0.30f32),
                    (880.00, -0.10),
                    (1046.50, 0.10),
                    (1174.66, 0.30),
                ];
                for (i, (hz, pan)) in notes.iter().enumerate() {
                    self.spawn_voice(
                        VoiceBus::Sfx,
                        VoiceKind::Kalimba {
                            freq_hz: *hz,
                            decay: 3.6,
                        },
                        i as f32 * 0.065,
                        0.75,
                        0.18,
                        *pan,
                    );
                }
            }
            SfxEvent::SailWhoosh => {
                self.spawn_voice(VoiceBus::Sfx, VoiceKind::SailWhoosh, 0.0, 0.65, 0.24, 0.0);
                self.spawn_voice(
                    VoiceBus::Sfx,
                    VoiceKind::WindChime {
                        freq_hz: 523.25,
                        decay: 2.4,
                    },
                    0.12,
                    1.0,
                    0.13,
                    0.22,
                );
            }
            SfxEvent::CoinClink => {
                self.spawn_voice(
                    VoiceBus::Sfx,
                    VoiceKind::Kalimba {
                        freq_hz: 880.00,
                        decay: 7.0,
                    },
                    0.0,
                    0.28,
                    0.16,
                    -0.08,
                );
                self.spawn_voice(
                    VoiceBus::Sfx,
                    VoiceKind::Kalimba {
                        freq_hz: 1318.51,
                        decay: 5.5,
                    },
                    0.065,
                    0.35,
                    0.16,
                    0.10,
                );
            }
        }
    }

    /// Schedule natural, non-repetitive stochastic micro-events (droplets, birds, bamboo knocks, bubbles, raindrops).
    fn tick_ambient_schedulers(&mut self, block_sec: f32) {
        if !self.snap.enabled || self.snap.muted_by_stealth || self.snap.ambient_volume <= 0.001 {
            return;
        }

        // 1. Riverbank droplets & wildlife (birds by day, warm crickets by night)
        if self.river_gain > 0.15 {
            self.t_droplet -= block_sec;
            if self.t_droplet <= 0.0 {
                self.t_droplet = self.rng.range(0.45, 1.35);
                let hz = self.rng.range(520.0, 960.0);
                let pan = self.rng.range(-0.72, 0.72);
                let amp = self.rng.range(0.032, 0.068) * self.river_gain;
                self.spawn_voice(
                    VoiceBus::Ambient,
                    VoiceKind::WaterDrop {
                        base_hz: hz,
                        chirp_ratio: 0.92,
                    },
                    0.0,
                    0.09,
                    amp,
                    pan,
                );
            }
        }

        if self.river_gain > 0.25 || self.bamboo_gain > 0.25 || self.maple_gain > 0.25 {
            self.t_bird_or_cricket -= block_sec;
            if self.t_bird_or_cricket <= 0.0 {
                let is_night = matches!(self.snap.time_of_day, TimeOfDay::Evening | TimeOfDay::Night);
                if is_night {
                    self.t_bird_or_cricket = self.rng.range(2.6, 5.8);
                    let pan = self.rng.range(-0.75, 0.75);
                    let hz = self.rng.range(3450.0, 3950.0);
                    let amp = 0.022 * (self.river_gain + self.bamboo_gain + self.maple_gain).min(1.0);
                    self.spawn_voice(
                        VoiceBus::Ambient,
                        VoiceKind::CricketChirp { freq_hz: hz },
                        0.0,
                        0.34,
                        amp,
                        pan,
                    );
                } else if self.snap.weather != WeatherKind::CozyRain {
                    self.t_bird_or_cricket = self.rng.range(4.2, 9.5);
                    let pan = self.rng.range(-0.70, 0.70);
                    let f0 = self.rng.range(2050.0, 2350.0);
                    let f1 = f0 + self.rng.range(420.0, 680.0);
                    let amp = self.rng.range(0.035, 0.055)
                        * (self.river_gain + self.bamboo_gain * 0.7 + self.maple_gain * 0.85).min(1.0);
                    self.spawn_voice(
                        VoiceBus::Ambient,
                        VoiceKind::BirdSyllable { f0, f1 },
                        0.0,
                        0.11,
                        amp,
                        pan,
                    );
                    self.spawn_voice(
                        VoiceBus::Ambient,
                        VoiceKind::BirdSyllable {
                            f0: f0 + 280.0,
                            f1: f1 + 220.0,
                        },
                        0.15,
                        0.13,
                        amp * 0.88,
                        pan,
                    );
                } else {
                    self.t_bird_or_cricket = 3.0;
                }
            }
        }

        // 2. Bamboo Mist Gorge zen shishi-odoshi hollow bamboo knock + soft mist drop
        if self.bamboo_gain > 0.25 {
            self.t_bamboo_knock -= block_sec;
            if self.t_bamboo_knock <= 0.0 {
                self.t_bamboo_knock = self.rng.range(5.2, 9.4);
                let base_hz = self.rng.range(298.0, 330.0);
                let amp = self.rng.range(0.19, 0.24) * self.bamboo_gain;
                self.spawn_voice(
                    VoiceBus::Ambient,
                    VoiceKind::BambooKnock { base_hz },
                    0.0,
                    0.25,
                    amp,
                    0.34,
                );
                self.spawn_voice(
                    VoiceBus::Ambient,
                    VoiceKind::WaterDrop {
                        base_hz: 470.0,
                        chirp_ratio: 0.88,
                    },
                    0.18,
                    0.095,
                    0.05 * self.bamboo_gain,
                    0.30,
                );
            }
        }

        // 3. Coral Cove gentle underwater reef bubbles (2-3 clustered soft bloops)
        if self.coral_gain > 0.25 {
            self.t_reef_bubble -= block_sec;
            if self.t_reef_bubble <= 0.0 {
                self.t_reef_bubble = self.rng.range(2.2, 4.4);
                let pan = self.rng.range(-0.62, 0.62);
                let count = if self.rng.f32() < 0.55 { 2 } else { 3 };
                for b in 0..count {
                    let hz = self.rng.range(340.0, 560.0) + (b as f32) * 45.0;
                    let delay = b as f32 * self.rng.range(0.11, 0.16);
                    let amp = self.rng.range(0.036, 0.058) * self.coral_gain;
                    self.spawn_voice(
                        VoiceBus::Ambient,
                        VoiceKind::WaterDrop {
                            base_hz: hz,
                            chirp_ratio: 0.85,
                        },
                        delay,
                        0.095,
                        amp,
                        (pan + (b as f32 - 1.0) * 0.08).clamp(-0.85, 0.85),
                    );
                }
            }
        }

        // 4. Cozy Rain water-surface droplet patters
        if self.rain_gain > 0.12 {
            self.t_raindrop -= block_sec;
            if self.t_raindrop <= 0.0 {
                self.t_raindrop = self.rng.range(0.065, 0.16);
                let hz = self.rng.range(780.0, 1520.0);
                let pan = self.rng.range(-0.85, 0.85);
                let amp = self.rng.range(0.014, 0.036) * self.rain_gain;
                self.spawn_voice(
                    VoiceBus::Ambient,
                    VoiceKind::WaterDrop {
                        base_hz: hz,
                        chirp_ratio: 0.72,
                    },
                    0.0,
                    0.065,
                    amp,
                    pan,
                );
            }
        }

        // 5. Custom Mixer: Cozy Campfire woody snaps & glowing ember crackles
        if self.campfire_gain > 0.10 {
            self.t_crackle -= block_sec;
            if self.t_crackle <= 0.0 {
                self.t_crackle = self.rng.range(0.055, 0.24);
                let pitch_hz = self.rng.range(920.0, 2950.0);
                let pan = self.rng.range(-0.55, 0.55);
                let amp = self.rng.range(0.045, 0.13) * self.campfire_gain;
                let dur = self.rng.range(0.012, 0.032);
                self.spawn_voice(
                    VoiceBus::Ambient,
                    VoiceKind::CampfireCrackle { pitch_hz },
                    0.0,
                    dur,
                    amp,
                    pan,
                );
            }
        }

        // 6. Maple Vale gentle autumn village wooden wind-chime & soft campfire pop
        if self.maple_gain > 0.25 {
            self.t_maple_chime -= block_sec;
            if self.t_maple_chime <= 0.0 {
                self.t_maple_chime = self.rng.range(6.0, 11.5);
                let notes = [523.25f32, 587.33, 659.25, 783.99, 880.0];
                let hz = notes[(self.rng.next_u32() as usize) % notes.len()];
                let pan = self.rng.range(0.15, 0.65);
                self.spawn_voice(
                    VoiceBus::Ambient,
                    VoiceKind::WindChime {
                        freq_hz: hz,
                        decay: 2.3,
                    },
                    0.0,
                    1.1,
                    0.055 * self.maple_gain,
                    pan,
                );
            }
        }

        // 7. Frostpine Valley crystalline alpine snow-chime & gentle warm spring droplet
        if self.frostpine_gain > 0.25 {
            self.t_frost_bell -= block_sec;
            if self.t_frost_bell <= 0.0 {
                self.t_frost_bell = self.rng.range(4.8, 9.2);
                if self.rng.f32() < 0.62 {
                    // Crystalline wintry alpine bell chime (Eb major pentatonic high shimmer)
                    let notes = [622.25f32, 698.46, 783.99, 932.33, 1046.5];
                    let hz = notes[(self.rng.next_u32() as usize) % notes.len()];
                    let pan = self.rng.range(-0.45, 0.55);
                    self.spawn_voice(
                        VoiceBus::Ambient,
                        VoiceKind::WindChime {
                            freq_hz: hz,
                            decay: 2.8,
                        },
                        0.0,
                        1.35,
                        0.048 * self.frostpine_gain,
                        pan,
                    );
                } else {
                    // Soft warm spring bubble pop beside Capybara's pocket!
                    let base_hz = self.rng.range(420.0, 680.0);
                    let pan = self.rng.range(-0.55, -0.15);
                    self.spawn_voice(
                        VoiceBus::Ambient,
                        VoiceKind::WaterDrop {
                            base_hz,
                            chirp_ratio: 0.72,
                        },
                        0.0,
                        0.09,
                        0.042 * self.frostpine_gain,
                        pan,
                    );
                }
            }
        }
    }

    #[inline]
    fn step_voice(v: &mut Voice, rng: &mut FastRng) -> (f32, f32) {
        if !v.active {
            return (0.0, 0.0);
        }
        if v.delay_samples > 0 {
            v.delay_samples -= 1;
            return (0.0, 0.0);
        }
        if v.pos_samples >= v.dur_samples {
            v.active = false;
            return (0.0, 0.0);
        }
        let i = v.pos_samples;
        let n = v.dur_samples.max(1);
        let u = i as f32 / n as f32;
        let t = i as f32 / SR_F;
        v.pos_samples += 1;

        let sample = match v.kind {
            VoiceKind::WaterDrop {
                base_hz,
                chirp_ratio,
            } => {
                let atk = if u < 0.2 {
                    (std::f32::consts::PI * (u * 5.0)).sin()
                } else {
                    1.0
                };
                let env = atk * (-u * 5.5).exp();
                let freq = base_hz * (1.0 + chirp_ratio * u.powf(1.25));
                v.phase += TAU * freq / SR_F;
                v.phase.sin() * env
            }
            VoiceKind::Kalimba { freq_hz, decay } => {
                let atk = (t / 0.006).min(1.0);
                let s = (TAU * freq_hz * t).sin() * (-t * decay).exp() * 0.80
                    + (TAU * freq_hz * 2.0 * t).sin() * (-t * (decay * 2.5)).exp() * 0.20
                    + (TAU * freq_hz * 2.98 * t).sin() * (-t * 28.0).exp() * 0.10;
                s * atk
            }
            VoiceKind::BambooKnock { base_hz } => {
                let atk = (t / 0.0025).min(1.0);
                let s = (TAU * base_hz * t).sin() * (-t * 24.0).exp() * 0.72
                    + (TAU * (base_hz * 1.74) * t).sin() * (-t * 38.0).exp() * 0.36
                    + (TAU * (base_hz * 2.92) * t).sin() * (-t * 68.0).exp() * 0.16;
                s * atk
            }
            VoiceKind::BirdSyllable { f0, f1 } => {
                let env = (std::f32::consts::PI * u).sin().powf(1.4);
                let freq = f0 + (f1 - f0) * (std::f32::consts::PI * u * 0.85).sin();
                v.phase += TAU * freq / SR_F;
                v.phase.sin() * env
            }
            VoiceKind::FrogCroak { f0, f1 } => {
                let pulse = 0.65 + 0.35 * (TAU * 42.0 * t).sin();
                let env = (std::f32::consts::PI * u).sin().powf(0.9) * pulse;
                let freq = f0 + (f1 - f0) * u.powf(0.75);
                v.phase += TAU * freq / SR_F;
                (v.phase.sin() * 0.65
                    + (v.phase * 2.0).sin() * 0.30
                    + (v.phase * 3.0).sin() * 0.12)
                    * env
            }
            VoiceKind::CricketChirp { freq_hz } => {
                let outer = (std::f32::consts::PI * u).sin();
                let pulses = (TAU * 16.0 * t).sin().max(0.0).powf(0.7);
                (TAU * freq_hz * t).sin() * outer * pulses
            }
            VoiceKind::WindChime { freq_hz, decay } => {
                let atk = (t / 0.025).min(1.0);
                let s = (TAU * freq_hz * t).sin() * (-t * decay).exp() * 0.78
                    + (TAU * freq_hz * 2.0 * t).sin() * (-t * (decay * 2.0)).exp() * 0.18
                    + (TAU * freq_hz * 3.01 * t).sin() * (-t * (decay * 3.6)).exp() * 0.06;
                s * atk
            }
            VoiceKind::SailWhoosh => {
                let env = (std::f32::consts::PI * u).sin().powf(1.3);
                let white = rng.f32() * 2.0 - 1.0;
                // Dynamic gentle low-pass noise swell
                let alpha = 0.04 + 0.12 * env;
                v.filt_state += alpha * (white - v.filt_state);
                v.filt_state * env * 1.4
            }
            VoiceKind::CampfireCrackle { pitch_hz } => {
                // Crisp organic woody ember snap: ultra-fast decay burst + warm woody resonance
                let env = (-t * 135.0).exp();
                let white = rng.f32() * 2.0 - 1.0;
                v.filt_state += 0.35 * (white - v.filt_state);
                let pop = (white - v.filt_state) * 0.72 + (TAU * pitch_hz * t).sin() * 0.38;
                pop * env
            }
        };

        (sample * v.gain_l, sample * v.gain_r)
    }

    /// Render interleaved stereo 16-bit PCM (`[L0, R0, L1, R1, ...]`).
    pub fn render_i16(&mut self, out: &mut [i16]) {
        let frames = out.len() / 2;
        if frames == 0 {
            return;
        }

        let target_master = if self.snap.should_output() { 1.0 } else { 0.0 };
        let target_amb = self.snap.ambient_volume.clamp(0.0, 1.0);
        let target_sfx = self.snap.sfx_volume.clamp(0.0, 1.0);
        let target_music = if self.snap.music_station.is_active() {
            self.snap.music_volume.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let target_river = if self.snap.biome == BiomeId::CozyRiverbank { 1.0 } else { 0.0 };
        let target_bamboo = if self.snap.biome == BiomeId::BambooMistGorge { 1.0 } else { 0.0 };
        let target_coral = if self.snap.biome == BiomeId::CoralCove { 1.0 } else { 0.0 };
        let target_maple = if self.snap.biome == BiomeId::MapleVale { 1.0 } else { 0.0 };
        let target_frostpine = if self.snap.biome == BiomeId::FrostpineValley { 1.0 } else { 0.0 };
        let target_rain = if self.snap.mixer_rain {
            1.0
        } else if self.snap.weather == WeatherKind::CozyRain {
            if self.snap.biome == BiomeId::FrostpineValley {
                0.36 // Soft hushed falling snow instead of harsh rain pattering!
            } else {
                1.0
            }
        } else {
            0.0
        };
        let target_breeze = if self.snap.weather == WeatherKind::Breezy
            || self.snap.mixer_breeze
            || matches!(self.snap.biome, BiomeId::MapleVale | BiomeId::FrostpineValley)
        {
            if self.snap.weather == WeatherKind::Breezy
                || self.snap.mixer_breeze
                || (self.snap.biome == BiomeId::FrostpineValley
                    && self.snap.weather == WeatherKind::CozyRain)
            {
                1.0
            } else if self.snap.biome == BiomeId::FrostpineValley {
                0.68
            } else {
                0.55
            }
        } else {
            0.0
        };
        let target_mist = if self.snap.weather == WeatherKind::Misty { 1.0 } else { 0.0 };
        let target_campfire = if self.snap.mixer_campfire {
            1.0
        } else if self.snap.biome == BiomeId::MapleVale {
            0.42
        } else {
            0.0
        };
        let target_vinyl = if self.snap.mixer_vinyl { 1.0 } else { 0.0 };
        let target_brown = if self.snap.mixer_brown_noise { 1.0 } else { 0.0 };
        let target_thunder = if self.snap.mixer_thunder { 1.0 } else { 0.0 };

        let mut frame_idx = 0usize;
        while frame_idx < frames {
            let block_len = (frames - frame_idx).min(64);
            let block_sec = block_len as f32 / SR_F;
            let t = self.sample_index as f32 / SR_F;

            // Smooth block-rate parameter ramps (zero clicks/pops)
            let fast_k = 1.0 - (-block_sec / 0.18).exp();
            let cross_k = 1.0 - (-block_sec / 0.85).exp();
            self.master_gain += (target_master - self.master_gain) * fast_k;
            self.ambient_gain += (target_amb - self.ambient_gain) * fast_k;
            self.sfx_gain += (target_sfx - self.sfx_gain) * fast_k;
            self.music_gain += (target_music - self.music_gain) * fast_k;
            self.river_gain += (target_river - self.river_gain) * cross_k;
            self.bamboo_gain += (target_bamboo - self.bamboo_gain) * cross_k;
            self.coral_gain += (target_coral - self.coral_gain) * cross_k;
            self.maple_gain += (target_maple - self.maple_gain) * cross_k;
            self.frostpine_gain += (target_frostpine - self.frostpine_gain) * cross_k;
            self.rain_gain += (target_rain - self.rain_gain) * cross_k;
            self.breeze_gain += (target_breeze - self.breeze_gain) * cross_k;
            self.mist_gain += (target_mist - self.mist_gain) * cross_k;
            self.campfire_gain += (target_campfire - self.campfire_gain) * cross_k;
            self.vinyl_gain += (target_vinyl - self.vinyl_gain) * cross_k;
            self.brown_gain += (target_brown - self.brown_gain) * cross_k;
            self.thunder_gain += (target_thunder - self.thunder_gain) * cross_k;

            // Prepare procedural music block (lazy-skipped when music is off)
            let music_active = self.snap.music_station.is_active() && self.music_gain > 0.001;
            if music_active {
                self.music.prepare_block(
                    self.snap.music_station,
                    self.snap.biome,
                    self.snap.is_break,
                    self.snap.pomodoro_auto_mood,
                    block_sec,
                );
            }

            // Distant thunder slow rolling swell scheduler
            if self.thunder_gain > 0.005 {
                self.t_thunder -= block_sec;
                if self.t_thunder <= 0.0 {
                    self.t_thunder = self.rng.range(11.0, 24.0);
                    self.thunder_env = 1.0;
                }
                self.thunder_env *= (-block_sec * 0.48).exp();
            } else {
                self.thunder_env *= (-block_sec * 1.5).exp();
            }

            // Update slowly evolving organic LFO filter modulations once per 64 samples
            let rv_lfo1 = 0.5 + 0.5 * (TAU * 0.23 * t).sin();
            let rv_lfo2 = 0.5 + 0.5 * (TAU * 0.37 * t + 1.4).sin();
            self.rv_bab_l.set_params(560.0 + 340.0 * rv_lfo1, 1.35);
            self.rv_bab_r.set_params(600.0 + 320.0 * rv_lfo2, 1.35);

            let bm_b1 = 0.5 + 0.5 * (TAU * 0.15 * t - 0.6).sin();
            let bm_b2 = 0.5 + 0.5 * (TAU * 0.11 * t + 0.9).sin();
            self.bm_wind_l.set_params(420.0 + 350.0 * bm_b1, 2.1);
            self.bm_wind_r.set_params(460.0 + 330.0 * bm_b2, 2.1);

            // Slow 7.2s coastal wave cycle for Coral Cove
            let wave_l = (0.5 + 0.5 * (TAU * (t / 7.2) - 1.1).sin()).powf(1.75);
            let wave_r = (0.5 + 0.5 * (TAU * (t / 7.2) - 1.42).sin()).powf(1.75);
            self.cr_surf_l.set_cutoff(130.0 + 260.0 * wave_l);
            self.cr_surf_r.set_cutoff(130.0 + 260.0 * wave_r);
            self.cr_foam_lp_l.set_cutoff(680.0 + 850.0 * wave_l);
            self.cr_foam_lp_r.set_cutoff(680.0 + 850.0 * wave_r);

            let brz_lfo = 0.5 + 0.5 * (TAU * 0.21 * t + 0.5).sin();
            self.brz_bp_l.set_params(880.0 + 480.0 * brz_lfo, 1.7);
            self.brz_bp_r.set_params(930.0 + 450.0 * (1.0 - brz_lfo), 1.7);

            self.tick_ambient_schedulers(block_sec);

            // Misty hush gently softens high-mid energy by ~15% for serene foggy atmosphere
            let mist_hush = 1.0 - 0.16 * self.mist_gain;
            let frenzy_spark = if self.snap.is_frenzy { 1.08 } else { 1.0 };

            for k in 0..block_len {
                let nl = self.pink_l.next(&mut self.rng);
                let nr = self.pink_r.next(&mut self.rng);

                let mut amb_l = 0.0f32;
                let mut amb_r = 0.0f32;

                if self.river_gain > 0.001 {
                    let low_l = self.rv_low_l.process(nl) * 0.42;
                    let low_r = self.rv_low_r.process(nr) * 0.42;
                    let mid_l = self.rv_bab_l.process(nl) * (0.14 + 0.10 * rv_lfo2) * mist_hush;
                    let mid_r = self.rv_bab_r.process(nr) * (0.14 + 0.10 * rv_lfo1) * mist_hush;
                    amb_l += (low_l + mid_l) * self.river_gain;
                    amb_r += (low_r + mid_r) * self.river_gain;
                }

                if self.bamboo_gain > 0.001 {
                    let wf_l = self.bm_wf_l.process(nl) * 0.36;
                    let wf_r = self.bm_wf_r.process(nr) * 0.28;
                    let wd_l = self.bm_wind_l.process(nl) * (0.05 + 0.15 * bm_b1.powf(1.6)) * mist_hush;
                    let wd_r = self.bm_wind_r.process(nr) * (0.05 + 0.15 * bm_b2.powf(1.6)) * mist_hush;
                    amb_l += (wf_l + wd_l) * self.bamboo_gain;
                    amb_r += (wf_r + wd_r) * self.bamboo_gain;
                }

                if self.coral_gain > 0.001 {
                    let surf_l = self.cr_surf_l.process(nl) * (0.24 + 0.42 * wave_l);
                    let surf_r = self.cr_surf_r.process(nr) * (0.24 + 0.42 * wave_r);
                    let foam_l = self.cr_foam_hp_l.process(self.cr_foam_lp_l.process(nl))
                        * (0.03 + 0.15 * wave_l.powf(2.1))
                        * mist_hush;
                    let foam_r = self.cr_foam_hp_r.process(self.cr_foam_lp_r.process(nr))
                        * (0.03 + 0.15 * wave_r.powf(2.1))
                        * mist_hush;
                    amb_l += (surf_l + foam_l) * self.coral_gain;
                    amb_r += (surf_r + foam_r) * self.coral_gain;
                }

                if self.maple_gain > 0.001 {
                    // Calm mirror autumn lake lap + soft crisp mountain breeze
                    let lap = 0.55 + 0.45 * (TAU * 0.18 * t).sin();
                    let ml = self.rv_low_l.process(nl) * 0.30 * lap
                        + self.rv_bab_l.process(nl) * 0.08 * mist_hush;
                    let mr = self.rv_low_r.process(nr) * 0.30 * lap
                        + self.rv_bab_r.process(nr) * 0.08 * mist_hush;
                    amb_l += ml * self.maple_gain;
                    amb_r += mr * self.maple_gain;
                }

                if self.frostpine_gain > 0.001 {
                    // Serene snowmelt alpine brook + hushed crisp pine winter wind
                    let hush = 0.60 + 0.40 * (TAU * 0.14 * t + 0.8).sin();
                    let fl = self.rv_low_l.process(nl) * 0.24 * hush
                        + self.bm_wind_l.process(nl) * 0.10 * mist_hush;
                    let fr = self.rv_low_r.process(nr) * 0.24 * hush
                        + self.bm_wind_r.process(nr) * 0.10 * mist_hush;
                    amb_l += fl * self.frostpine_gain;
                    amb_r += fr * self.frostpine_gain;
                }

                if self.rain_gain > 0.001 {
                    let rl = self.rain_hp_l.process(self.rain_lp_l.process(nl)) * 0.32;
                    let rr = self.rain_hp_r.process(self.rain_lp_r.process(nr)) * 0.32;
                    amb_l += rl * self.rain_gain;
                    amb_r += rr * self.rain_gain;
                }

                if self.breeze_gain > 0.001 {
                    let bl = self.brz_bp_l.process(nl) * (0.06 + 0.08 * brz_lfo);
                    let br = self.brz_bp_r.process(nr) * (0.06 + 0.08 * (1.0 - brz_lfo));
                    amb_l += bl * self.breeze_gain;
                    amb_r += br * self.breeze_gain;
                }

                if self.campfire_gain > 0.001 {
                    let flicker = 0.78 + 0.22 * (TAU * 0.43 * t + 0.7).sin();
                    let fl = self.fire_lp_l.process(nl) * 0.48 * flicker
                        + self.fire_bp_l.process(nl) * 0.08;
                    let fr = self.fire_lp_r.process(nr) * 0.48 * flicker
                        + self.fire_bp_r.process(nr) * 0.08;
                    amb_l += fl * self.campfire_gain;
                    amb_r += fr * self.campfire_gain;
                }

                // Feature 24: Vinyl Crackle & Tape Hiss (lazy-skipped when OFF)
                if self.vinyl_gain > 0.001 {
                    let hiss_l = self.vinyl_lp_l.process(nl) * 0.075;
                    let hiss_r = self.vinyl_lp_r.process(nr) * 0.075;
                    if self.rng.f32() < 0.00055 {
                        self.vinyl_pop_l += self.rng.range(-0.32, 0.32);
                    }
                    if self.rng.f32() < 0.00055 {
                        self.vinyl_pop_r += self.rng.range(-0.32, 0.32);
                    }
                    self.vinyl_pop_l *= 0.84;
                    self.vinyl_pop_r *= 0.84;
                    amb_l += (hiss_l + self.vinyl_pop_l) * self.vinyl_gain;
                    amb_r += (hiss_r + self.vinyl_pop_r) * self.vinyl_gain;
                }

                // Feature 24: Deep Focus Brown Noise (1/f^2 leaky integrator, <0.1% CPU)
                if self.brown_gain > 0.001 {
                    let wl = self.rng.f32() * 2.0 - 1.0;
                    let wr = self.rng.f32() * 2.0 - 1.0;
                    self.brown_acc_l = (self.brown_acc_l * 0.985 + wl * 0.045).clamp(-1.0, 1.0);
                    self.brown_acc_r = (self.brown_acc_r * 0.985 + wr * 0.045).clamp(-1.0, 1.0);
                    let bl = self.brown_lp_l.process(self.brown_acc_l) * 0.42;
                    let br = self.brown_lp_r.process(self.brown_acc_r) * 0.42;
                    amb_l += bl * self.brown_gain;
                    amb_r += br * self.brown_gain;
                }

                // Feature 24: Soft Rolling Distant Thunder
                if self.thunder_gain > 0.001 && self.thunder_env > 0.005 {
                    let swell = self.thunder_env * (0.65 + 0.35 * (TAU * 0.65 * t).sin());
                    let tl = self.thunder_lp_l.process(nl) * 0.72 * swell;
                    let tr = self.thunder_lp_r.process(nr) * 0.72 * swell;
                    amb_l += tl * self.thunder_gain;
                    amb_r += tr * self.thunder_gain;
                }

                // Feature 24: Procedural Cozy Music Engine (lazy-skipped when OFF!)
                let (mus_l, mus_r) = if music_active {
                    self.music.next_sample(
                        self.snap.music_station,
                        self.snap.biome,
                        self.snap.is_break,
                        self.snap.pomodoro_auto_mood,
                    )
                } else {
                    (0.0, 0.0)
                };

                // Sum polyphonic ambient & SFX voices
                let mut v_amb_l = 0.0f32;
                let mut v_amb_r = 0.0f32;
                let mut v_sfx_l = 0.0f32;
                let mut v_sfx_r = 0.0f32;
                for v in self.voices.iter_mut() {
                    if !v.active {
                        continue;
                    }
                    let (vl, vr) = Self::step_voice(v, &mut self.rng);
                    match v.bus {
                        VoiceBus::Ambient => {
                            v_amb_l += vl;
                            v_amb_r += vr;
                        }
                        VoiceBus::Sfx => {
                            v_sfx_l += vl;
                            v_sfx_r += vr;
                        }
                    }
                }

                let mix_l = self.out_hp_l.process(
                    (amb_l + v_amb_l) * self.ambient_gain * frenzy_spark
                        + mus_l * self.music_gain
                        + v_sfx_l * self.sfx_gain,
                );
                let mix_r = self.out_hp_r.process(
                    (amb_r + v_amb_r) * self.ambient_gain * frenzy_spark
                        + mus_r * self.music_gain
                        + v_sfx_r * self.sfx_gain,
                );

                // Warm musical gain + gentle tanh soft-clipping limiter (never clips!)
                let out_l = (mix_l * self.master_gain * 1.95).tanh();
                let out_r = (mix_r * self.master_gain * 1.95).tanh();

                let dst = (frame_idx + k) * 2;
                out[dst] = (out_l * 31_000.0).round().clamp(-32_767.0, 32_767.0) as i16;
                out[dst + 1] = (out_r * 31_000.0).round().clamp(-32_767.0, 32_767.0) as i16;
            }

            frame_idx += block_len;
            self.sample_index = self.sample_index.wrapping_add(block_len as u64);
        }
    }
}
