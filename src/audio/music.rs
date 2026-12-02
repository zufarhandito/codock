//! Pure-Rust procedural stereo 44.1 kHz cozy music synthesizer for Codock.
//!
//! Zero external crates, zero audio sample files, zero per-sample heap allocations:
//! - 4 distinct cozy stations (`LoFi`, `Piano`, `Biome`, `EightBit`) + `Off`
//! - Generative extended jazz / pentatonic / lydian progressions (never repetitive)
//! - Strict 6-voice polyphony cap + lazy swung boom-bap drum synth + warm stereo tape delay
//! - Pomodoro Auto-Mood modulation (warmer/calmer in Focus, brighter/breezier in Break)
//! - Total memory footprint < 56 KB; lazy-skipped at 0% CPU when station is `Off`.

use crate::core::biome::BiomeId;
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

use super::synth::SAMPLE_RATE;

const SR_F: f32 = SAMPLE_RATE as f32;
const MAX_HARMONIC_VOICES: usize = 6;
const DELAY_LEN_L: usize = 4096; // ~92.9 ms @ 44.1 kHz
const DELAY_LEN_R: usize = 5512; // ~125.0 ms @ 44.1 kHz (subtle Haas stereo warmth)

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MusicStation {
    Off,
    LoFi,
    Piano,
    Biome,
    EightBit,
}

impl Default for MusicStation {
    fn default() -> Self {
        MusicStation::LoFi
    }
}

impl MusicStation {
    pub const ALL: [MusicStation; 5] = [
        MusicStation::LoFi,
        MusicStation::Piano,
        MusicStation::Biome,
        MusicStation::EightBit,
        MusicStation::Off,
    ];

    pub fn is_active(self) -> bool {
        self != MusicStation::Off
    }

    pub fn short_label(self) -> &'static str {
        match self {
            MusicStation::LoFi => "LOFI",
            MusicStation::Piano => "PIANO",
            MusicStation::Biome => "BIOME",
            MusicStation::EightBit => "8BIT",
            MusicStation::Off => "OFF",
        }
    }

    pub fn display_title(self, biome: BiomeId) -> &'static str {
        match self {
            MusicStation::LoFi => "LO-FI BEATS",
            MusicStation::Piano => "COZY PIANO",
            MusicStation::Biome => match biome {
                BiomeId::CozyRiverbank => "BIOME: RIVER",
                BiomeId::BambooMistGorge => "BIOME: BAMBOO",
                BiomeId::CoralCove => "BIOME: CORAL",
                BiomeId::MapleVale => "BIOME: MAPLE",
                BiomeId::FrostpineValley => "BIOME: FROST",
            },
            MusicStation::EightBit => "8-BIT LULLABY",
            MusicStation::Off => "AMBIENCE ONLY",
        }
    }

    pub fn bpm(self, biome: BiomeId) -> u16 {
        match self {
            MusicStation::Off => 0,
            MusicStation::LoFi => 72,
            MusicStation::Piano => 62,
            MusicStation::Biome => match biome {
                BiomeId::CozyRiverbank => 70,
                BiomeId::BambooMistGorge => 64,
                BiomeId::CoralCove => 74,
                BiomeId::MapleVale => 66,
                BiomeId::FrostpineValley => 62,
            },
            MusicStation::EightBit => 76,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioPreset {
    RainyLofi,
    DeepWork,
    NightCamp,
    ZenStudy,
}

#[derive(Clone, Copy)]
enum Timbre {
    Rhodes,
    FeltPiano,
    KotoPluck,
    Kalimba,
    MusicBox,
    SoftPulse,
    WarmBass,
}

#[derive(Clone, Copy)]
struct NoteVoice {
    active: bool,
    timbre: Timbre,
    freq_hz: f32,
    phase: f32,
    mod_phase: f32,
    age_sec: f32,
    dur_sec: f32,
    gain_l: f32,
    gain_r: f32,
}

impl Default for NoteVoice {
    fn default() -> Self {
        Self {
            active: false,
            timbre: Timbre::Rhodes,
            freq_hz: 220.0,
            phase: 0.0,
            mod_phase: 0.0,
            age_sec: 0.0,
            dur_sec: 1.0,
            gain_l: 0.0,
            gain_r: 0.0,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct KickDrum {
    active: bool,
    age: f32,
    phase: f32,
    vel: f32,
}

#[derive(Clone, Copy, Default)]
struct SnareDrum {
    active: bool,
    age: f32,
    phase: f32,
    vel: f32,
    lp: f32,
}

#[derive(Clone, Copy, Default)]
struct HiHatDrum {
    active: bool,
    age: f32,
    vel: f32,
    hp_prev: f32,
}

#[derive(Clone)]
struct SimpleLP {
    a: f32,
    y: f32,
}

impl SimpleLP {
    fn new(cutoff_hz: f32) -> Self {
        let mut s = Self { a: 0.1, y: 0.0 };
        s.set_cutoff(cutoff_hz);
        s
    }

    #[inline]
    fn set_cutoff(&mut self, cutoff_hz: f32) {
        let c = cutoff_hz.clamp(120.0, SR_F * 0.42);
        self.a = 1.0 - (-TAU * c / SR_F).exp();
    }

    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        self.y += self.a * (x - self.y);
        self.y
    }
}

#[derive(Clone)]
struct MusicRng {
    state: u64,
}

impl MusicRng {
    fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 { 0xC0D0_C412_9E37_79B9 } else { seed },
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

    #[inline]
    fn f32(&mut self) -> f32 {
        (self.next_u32() as f32) * (1.0 / 4_294_967_296.0)
    }

    #[inline]
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.f32()
    }
}

#[inline]
fn midi_to_hz(midi: i32) -> f32 {
    440.0 * 2.0f32.powf((midi as f32 - 69.0) / 12.0)
}

/// Lush 4-note chord progressions (MIDI pitches):
/// Bank 0: Warm Lo-Fi Jazz (Fmaj7 -> Em7 -> Dm9 -> Cmaj7)
/// Bank 1: Late-Night Minor Chill (Am7 -> Dm9 -> G7sus4 -> Cmaj9)
/// Bank 2: Cozy Felt Piano / Ghibli (Cmaj7 -> Gmaj7 -> Am7 -> Fmaj7)
/// Bank 3: Zen Pentatonic (D4-E4-G4-A4-B4 voicings)
/// Bank 4: Coral Lydian (Fmaj7 -> G6 -> Em7 -> Am7)
/// Bank 5: Autumn Maple (Dmaj9 -> Bm7 -> Gmaj7 -> A6)
const PROG_LOFI_A: [[i32; 4]; 4] = [
    [53, 57, 60, 64], // Fmaj7
    [52, 55, 59, 62], // Em7
    [50, 53, 57, 60], // Dm7
    [48, 52, 55, 59], // Cmaj7
];
const PROG_LOFI_B: [[i32; 4]; 4] = [
    [57, 60, 64, 67], // Am7
    [50, 53, 57, 64], // Dm9
    [55, 60, 62, 65], // G7sus4
    [48, 55, 59, 62], // Cmaj9
];
const PROG_LOFI_C: [[i32; 4]; 4] = [
    [50, 53, 57, 64], // Dm9
    [55, 59, 62, 64], // G13
    [52, 55, 59, 62], // Em7
    [57, 60, 62, 67], // Am11
];
const PROG_PIANO: [[i32; 4]; 4] = [
    [48, 55, 60, 64], // Cmaj
    [55, 59, 62, 66], // Gmaj7
    [57, 60, 64, 67], // Am7
    [53, 57, 60, 64], // Fmaj7
];
const PROG_PIANO_B: [[i32; 4]; 4] = [
    [53, 57, 60, 64], // Fmaj7
    [52, 55, 59, 64], // Em7
    [57, 60, 64, 71], // Am9
    [55, 59, 62, 64], // G6
];
const PROG_BAMBOO: [[i32; 4]; 4] = [
    [50, 57, 62, 64], // Dsus2
    [52, 59, 64, 67], // Em7
    [55, 62, 64, 69], // G6/9
    [57, 62, 64, 69], // Asus4
];
const PROG_CORAL: [[i32; 4]; 4] = [
    [53, 60, 64, 69], // Fmaj7
    [55, 59, 64, 67], // G6
    [52, 59, 62, 67], // Em7
    [57, 60, 64, 69], // Am
];
const PROG_MAPLE: [[i32; 4]; 4] = [
    [50, 57, 61, 64], // Dmaj9
    [47, 54, 57, 62], // Bm7
    [55, 59, 62, 66], // Gmaj7
    [57, 61, 64, 66], // A6
];
const PROG_FROSTPINE: [[i32; 4]; 4] = [
    [51, 58, 62, 65], // Ebmaj9
    [48, 55, 58, 62], // Cm9
    [56, 60, 63, 67], // Abmaj7
    [58, 62, 65, 67], // Bb6
];

const SCALE_C_PENT: [i32; 6] = [72, 74, 76, 79, 81, 84];
const SCALE_D_ZEN: [i32; 6] = [69, 71, 74, 76, 79, 81];
const SCALE_D_AUTUMN: [i32; 6] = [74, 76, 78, 81, 83, 86];
const SCALE_EB_WINTER: [i32; 6] = [75, 77, 79, 82, 84, 87];

pub struct CozyMusicEngine {
    rng: MusicRng,
    voices: [NoteVoice; MAX_HARMONIC_VOICES],
    next_voice_slot: usize,
    bass: NoteVoice,
    kick: KickDrum,
    snare: SnareDrum,
    hat: HiHatDrum,

    // Step sequencer (16th-note grid)
    step_samples_rem: f32,
    step_idx: usize,
    bar_idx: usize,
    prog_variant: usize,
    wobble_phase: f32,

    // Stereo tape warmth delay + cassette low-pass filter
    delay_l: Box<[f32]>,
    delay_r: Box<[f32]>,
    delay_pos_l: usize,
    delay_pos_r: usize,
    lp_l: SimpleLP,
    lp_r: SimpleLP,
    current_cutoff: f32,

    // Active station tracking
    last_station: MusicStation,
    last_biome: BiomeId,
}

impl CozyMusicEngine {
    pub fn new() -> Self {
        Self {
            rng: MusicRng::new(0x51A0_C0D0_72B9_1234),
            voices: [NoteVoice::default(); MAX_HARMONIC_VOICES],
            next_voice_slot: 0,
            bass: NoteVoice::default(),
            kick: KickDrum::default(),
            snare: SnareDrum::default(),
            hat: HiHatDrum::default(),
            step_samples_rem: 0.0, // trigger beat 0 immediately for instant cozy feel!
            step_idx: 0,
            bar_idx: 0,
            prog_variant: 0,
            wobble_phase: 0.0,
            delay_l: vec![0.0f32; DELAY_LEN_L].into_boxed_slice(),
            delay_r: vec![0.0f32; DELAY_LEN_R].into_boxed_slice(),
            delay_pos_l: 0,
            delay_pos_r: 0,
            lp_l: SimpleLP::new(2600.0),
            lp_r: SimpleLP::new(2600.0),
            current_cutoff: 2600.0,
            last_station: MusicStation::Off,
            last_biome: BiomeId::CozyRiverbank,
        }
    }

    fn spawn_note(&mut self, timbre: Timbre, midi: i32, dur_sec: f32, gain: f32, pan: f32) {
        let idx = self
            .voices
            .iter()
            .position(|v| !v.active)
            .unwrap_or_else(|| {
                let s = self.next_voice_slot % MAX_HARMONIC_VOICES;
                self.next_voice_slot = self.next_voice_slot.wrapping_add(1);
                s
            });
        let p = pan.clamp(-0.75, 0.75);
        let gain_l = gain * (0.5 * (1.0 - p)).sqrt() * 1.35;
        let gain_r = gain * (0.5 * (1.0 + p)).sqrt() * 1.35;
        self.voices[idx] = NoteVoice {
            active: true,
            timbre,
            freq_hz: midi_to_hz(midi),
            phase: 0.0,
            mod_phase: 0.0,
            age_sec: 0.0,
            dur_sec: dur_sec.max(0.15),
            gain_l,
            gain_r,
        };
    }

    fn spawn_bass(&mut self, midi: i32, dur_sec: f32, gain: f32) {
        self.bass = NoteVoice {
            active: true,
            timbre: Timbre::WarmBass,
            freq_hz: midi_to_hz(midi - 12),
            phase: 0.0,
            mod_phase: 0.0,
            age_sec: 0.0,
            dur_sec: dur_sec.max(0.3),
            gain_l: gain,
            gain_r: gain,
        };
    }

    fn active_chord(&self, station: MusicStation, biome: BiomeId) -> [i32; 4] {
        let bar = self.bar_idx % 4;
        match station {
            MusicStation::LoFi => match self.prog_variant % 3 {
                0 => PROG_LOFI_A[bar],
                1 => PROG_LOFI_B[bar],
                _ => PROG_LOFI_C[bar],
            },
            MusicStation::Piano => match self.prog_variant % 3 {
                0 => PROG_PIANO[bar],
                1 => PROG_PIANO_B[bar],
                _ => PROG_LOFI_A[bar],
            },
            MusicStation::Biome => match biome {
                BiomeId::CozyRiverbank => {
                    if self.prog_variant % 2 == 0 {
                        PROG_LOFI_A[bar]
                    } else {
                        PROG_LOFI_C[bar]
                    }
                }
                BiomeId::BambooMistGorge => PROG_BAMBOO[bar],
                BiomeId::CoralCove => PROG_CORAL[bar],
                BiomeId::MapleVale => PROG_MAPLE[bar],
                BiomeId::FrostpineValley => PROG_FROSTPINE[bar],
            },
            MusicStation::EightBit => {
                if self.prog_variant % 2 == 0 {
                    PROG_PIANO[bar]
                } else {
                    PROG_CORAL[bar]
                }
            }
            MusicStation::Off => PROG_LOFI_A[0],
        }
    }

    fn trigger_step(
        &mut self,
        station: MusicStation,
        biome: BiomeId,
        is_break: bool,
        pomodoro_auto_mood: bool,
    ) {
        let step = self.step_idx;
        let chord = self.active_chord(station, biome);
        let melody_boost = if pomodoro_auto_mood && is_break {
            1.15
        } else {
            0.92
        };

        // Beat 0 of each bar: trigger warm chord + soft root bass
        if step == 0 {
            let (timbre, dur, chord_gain) = match station {
                MusicStation::LoFi => (Timbre::Rhodes, 3.1, 0.145),
                MusicStation::Piano => (Timbre::FeltPiano, 3.8, 0.155),
                MusicStation::Biome => match biome {
                    BiomeId::CozyRiverbank => (Timbre::Rhodes, 3.1, 0.14),
                    BiomeId::BambooMistGorge => (Timbre::KotoPluck, 2.4, 0.13),
                    BiomeId::CoralCove => (Timbre::Kalimba, 2.5, 0.135),
                    BiomeId::MapleVale => (Timbre::FeltPiano, 3.4, 0.145),
                    BiomeId::FrostpineValley => (Timbre::FeltPiano, 3.9, 0.14),
                },
                MusicStation::EightBit => (Timbre::SoftPulse, 1.4, 0.085),
                MusicStation::Off => return,
            };
            // Play 3–4 voices of the chord with subtle stereo spread
            let count = if station == MusicStation::EightBit { 3 } else { 4 };
            for (i, &midi) in chord.iter().take(count).enumerate() {
                let pan = -0.32 + (i as f32) * 0.21;
                let vel = chord_gain * self.rng.range(0.88, 1.05);
                self.spawn_note(timbre, midi, dur, vel, pan);
            }
            if !matches!(station, MusicStation::Piano) || self.bar_idx % 2 == 0 {
                let bass_gain = if station == MusicStation::Piano { 0.12 } else { 0.19 };
                self.spawn_bass(chord[0], 2.9, bass_gain);
            }
        }

        // Station-specific rhythmic phrasing & melody ornaments
        match station {
            MusicStation::LoFi => {
                // Lazy Boom-Bap drum pattern (subtle, warm, never overpowering)
                if step == 0 || step == 10 || (step == 7 && self.rng.f32() < 0.35) {
                    self.kick = KickDrum {
                        active: true,
                        age: 0.0,
                        phase: 0.0,
                        vel: if step == 0 { 0.34 } else { 0.25 },
                    };
                }
                if step == 4 || step == 12 {
                    self.snare = SnareDrum {
                        active: true,
                        age: 0.0,
                        phase: 0.0,
                        vel: self.rng.range(0.16, 0.21),
                        lp: 0.0,
                    };
                }
                if step % 2 == 0 && self.rng.f32() < 0.74 {
                    self.hat = HiHatDrum {
                        active: true,
                        age: 0.0,
                        vel: if step % 4 == 2 { 0.054 } else { 0.036 },
                        hp_prev: 0.0,
                    };
                }
                // Warm bass passing step on bar turnaround (step 14) for organic groove
                if step == 14 && self.bar_idx % 2 == 1 && self.rng.f32() < 0.65 {
                    self.spawn_bass(chord[0] + 2, 0.75, 0.14);
                }
                // Occasional gentle Rhodes top-note fill on offbeats
                if (step == 6 || step == 10 || step == 14) && self.rng.f32() < 0.44 * melody_boost {
                    let note = SCALE_C_PENT[(self.rng.next_u32() as usize) % SCALE_C_PENT.len()];
                    let pan = self.rng.range(-0.4, 0.4);
                    self.spawn_note(Timbre::Rhodes, note, 1.65, 0.092 * melody_boost, pan);
                }
            }
            MusicStation::Piano => {
                // Zero drums! Sparse, breathing felt-piano melody notes
                if (step == 4 || step == 8 || step == 12 || step == 14)
                    && self.rng.f32() < 0.48 * melody_boost
                {
                    let note = SCALE_C_PENT[(self.rng.next_u32() as usize) % SCALE_C_PENT.len()];
                    let pan = self.rng.range(-0.35, 0.35);
                    self.spawn_note(Timbre::FeltPiano, note, 2.6, 0.105 * melody_boost, pan);
                }
            }
            MusicStation::Biome => match biome {
                BiomeId::CozyRiverbank => {
                    if step == 0 || step == 10 {
                        self.kick = KickDrum { active: true, age: 0.0, phase: 0.0, vel: 0.26 };
                    }
                    if step == 4 || step == 12 {
                        self.snare = SnareDrum { active: true, age: 0.0, phase: 0.0, vel: 0.14, lp: 0.0 };
                    }
                    if (step == 6 || step == 12) && self.rng.f32() < 0.45 * melody_boost {
                        let note = SCALE_C_PENT[(self.rng.next_u32() as usize) % SCALE_C_PENT.len()];
                        let pan = self.rng.range(-0.3, 0.3);
                        self.spawn_note(Timbre::Rhodes, note, 1.8, 0.085, pan);
                    }
                }
                BiomeId::BambooMistGorge => {
                    // Zen pentatonic Koto plucks, zero drums!
                    if (step == 3 || step == 6 || step == 10 || step == 14)
                        && self.rng.f32() < 0.55 * melody_boost
                    {
                        let note = SCALE_D_ZEN[(self.rng.next_u32() as usize) % SCALE_D_ZEN.len()];
                        let pan = self.rng.range(-0.45, 0.45);
                        self.spawn_note(Timbre::KotoPluck, note, 1.9, 0.115, pan);
                    }
                }
                BiomeId::CoralCove => {
                    // Tropical Kalimba bounce + light brushed rim
                    if step == 0 || step == 6 || step == 10 {
                        let n = chord[(step / 2) % 4] + 12;
                        let pan = self.rng.range(-0.4, 0.4);
                        self.spawn_note(Timbre::Kalimba, n, 1.2, 0.095, pan);
                    }
                    if step == 4 || step == 12 {
                        self.hat = HiHatDrum { active: true, age: 0.0, vel: 0.055, hp_prev: 0.0 };
                    }
                }
                BiomeId::MapleVale => {
                    // Cozy autumn music-box overtones over felt chords
                    if (step == 4 || step == 10 || step == 14) && self.rng.f32() < 0.52 * melody_boost {
                        let note = SCALE_D_AUTUMN[(self.rng.next_u32() as usize) % SCALE_D_AUTUMN.len()];
                        let pan = self.rng.range(-0.4, 0.4);
                        self.spawn_note(Timbre::MusicBox, note, 2.2, 0.085, pan);
                    }
                }
                BiomeId::FrostpineValley => {
                    // Ethereal crystalline winter celesta / snow-bell melody over warm felt chords
                    if (step == 2 || step == 6 || step == 10 || step == 14)
                        && self.rng.f32() < 0.56 * melody_boost
                    {
                        let note = SCALE_EB_WINTER[(self.rng.next_u32() as usize) % SCALE_EB_WINTER.len()];
                        let pan = self.rng.range(-0.48, 0.48);
                        self.spawn_note(Timbre::MusicBox, note, 2.7, 0.09 * melody_boost, pan);
                    }
                }
            },
            MusicStation::EightBit => {
                // Soft low-passed 8-bit lullaby arpeggio (gentle, dreamy)
                if step % 2 == 0 {
                    let note = chord[(step / 2) % 4] + if step >= 8 { 12 } else { 0 };
                    self.spawn_note(Timbre::SoftPulse, note, 0.42, 0.078, if step % 4 == 0 { -0.25 } else { 0.25 });
                }
                if step == 0 || step == 8 {
                    self.kick = KickDrum { active: true, age: 0.0, phase: 0.0, vel: 0.20 };
                }
                if step == 4 || step == 12 {
                    self.hat = HiHatDrum { active: true, age: 0.0, vel: 0.04, hp_prev: 0.0 };
                }
            }
            MusicStation::Off => {}
        }

        // Advance 16-step bar counter & rotate chord progression every 4 bars
        self.step_idx += 1;
        if self.step_idx >= 16 {
            self.step_idx = 0;
            self.bar_idx = self.bar_idx.wrapping_add(1);
            if self.bar_idx % 4 == 0 && self.rng.f32() < 0.65 {
                self.prog_variant = self.prog_variant.wrapping_add(1);
            }
        }
    }

    #[inline]
    fn step_note(v: &mut NoteVoice, wobble: f32) -> (f32, f32) {
        if !v.active {
            return (0.0, 0.0);
        }
        v.age_sec += 1.0 / SR_F;
        if v.age_sec >= v.dur_sec {
            v.active = false;
            return (0.0, 0.0);
        }
        let t = v.age_sec;
        let f = v.freq_hz * wobble;
        let dp = TAU * f / SR_F;
        v.phase += dp;
        if v.phase > TAU {
            v.phase -= TAU;
        }

        let s = match v.timbre {
            Timbre::Rhodes => {
                // Classic 2-op FM Electric Piano: warm tine attack fading into silky sine body
                let atk = (t / 0.012).min(1.0);
                let env = atk * (-t * 1.15).exp();
                let mod_idx = 1.35 * (-t * 4.2).exp();
                v.mod_phase += dp * 2.0;
                if v.mod_phase > TAU {
                    v.mod_phase -= TAU;
                }
                (v.phase + mod_idx * v.mod_phase.sin()).sin() * env
            }
            Timbre::FeltPiano => {
                let atk = (t / 0.022).min(1.0);
                let env = atk * (-t * 0.92).exp();
                (v.phase.sin() * 0.78
                    + (v.phase * 2.0).sin() * 0.19 * (-t * 1.6).exp()
                    + (v.phase * 3.0).sin() * 0.06 * (-t * 2.8).exp())
                    * env
            }
            Timbre::KotoPluck => {
                let atk = (t / 0.004).min(1.0);
                let env = atk * (-t * 1.9).exp();
                (v.phase.sin() * 0.65
                    + (v.phase * 2.0).sin() * 0.25 * (-t * 3.5).exp()
                    + (v.phase * 3.01).sin() * 0.14 * (-t * 6.0).exp())
                    * env
            }
            Timbre::Kalimba => {
                let atk = (t / 0.006).min(1.0);
                let env = atk * (-t * 2.1).exp();
                (v.phase.sin() * 0.80 + (v.phase * 2.95).sin() * 0.16 * (-t * 7.5).exp()) * env
            }
            Timbre::MusicBox => {
                let atk = (t / 0.005).min(1.0);
                let env = atk * (-t * 1.45).exp();
                (v.phase.sin() * 0.72 + (v.phase * 2.0).sin() * 0.22 + (v.phase * 4.02).sin() * 0.08 * (-t * 4.5).exp())
                    * env
            }
            Timbre::SoftPulse => {
                let atk = (t / 0.010).min(1.0);
                let rel = ((v.dur_sec - t) / 0.08).clamp(0.0, 1.0);
                let env = atk * rel * (-t * 2.2).exp();
                // Softened 25% pulse wave (blended with sine to avoid piercing aliasing)
                let pulse = if v.phase < TAU * 0.25 { 0.7 } else { -0.3 };
                (pulse * 0.45 + v.phase.sin() * 0.55) * env
            }
            Timbre::WarmBass => {
                let atk = (t / 0.025).min(1.0);
                let env = atk * (-t * 0.85).exp();
                // Triangle-warmed sub-bass
                (v.phase.sin() * 0.84 + (v.phase * 2.0).sin() * 0.16) * env
            }
        };

        (s * v.gain_l, s * v.gain_r)
    }

    /// Block-rate update (called once every 64 samples).
    pub fn prepare_block(
        &mut self,
        station: MusicStation,
        biome: BiomeId,
        is_break: bool,
        pomodoro_auto_mood: bool,
        block_sec: f32,
    ) {
        if station != self.last_station || (station == MusicStation::Biome && biome != self.last_biome) {
            self.last_station = station;
            self.last_biome = biome;
            // Reset bar cleanly so switching stations feels immediate
            self.step_idx = 0;
            self.step_samples_rem = 0.0;
        }
        // Smooth cassette warmth low-pass target (Pomodoro Auto-Mood!)
        let base_cutoff = match station {
            MusicStation::EightBit => 1950.0,
            MusicStation::LoFi => 2550.0,
            MusicStation::Piano => 3200.0,
            MusicStation::Biome => 2900.0,
            MusicStation::Off => 2600.0,
        };
        let target_cutoff = if pomodoro_auto_mood {
            if is_break {
                base_cutoff * 1.24
            } else {
                base_cutoff * 0.86
            }
        } else {
            base_cutoff
        };
        let k = 1.0 - (-block_sec / 0.45).exp();
        self.current_cutoff += (target_cutoff - self.current_cutoff) * k;
        self.lp_l.set_cutoff(self.current_cutoff);
        self.lp_r.set_cutoff(self.current_cutoff);
    }

    /// Render 1 stereo sample of procedural music (`[-1.0, 1.0]`).
    #[inline]
    pub fn next_sample(
        &mut self,
        station: MusicStation,
        biome: BiomeId,
        is_break: bool,
        pomodoro_auto_mood: bool,
    ) -> (f32, f32) {
        if !station.is_active() {
            return (0.0, 0.0);
        }

        // Advance step sequencer clock with human lo-fi swing on even 16th steps!
        if self.step_samples_rem <= 0.0 {
            let bpm = station.bpm(biome).max(50) as f32;
            let base_step_samples = (SR_F * 60.0) / (bpm * 4.0);
            let swing = if matches!(station, MusicStation::LoFi) {
                if self.step_idx % 2 == 0 { 1.10 } else { 0.90 }
            } else {
                1.0
            };
            self.trigger_step(station, biome, is_break, pomodoro_auto_mood);
            self.step_samples_rem += base_step_samples * swing;
        }
        self.step_samples_rem -= 1.0;

        // Subtle cassette tape pitch wobble (~0.32 Hz, ±0.22% only for Lo-Fi / Maple)
        self.wobble_phase += TAU * 0.32 / SR_F;
        if self.wobble_phase > TAU {
            self.wobble_phase -= TAU;
        }
        let wobble_depth = match station {
            MusicStation::LoFi => 0.0022,
            MusicStation::Biome if biome == BiomeId::CozyRiverbank => 0.0014,
            _ => 0.0005,
        };
        let wobble = 1.0 + self.wobble_phase.sin() * wobble_depth;

        let mut l = 0.0f32;
        let mut r = 0.0f32;

        // Harmonic voices (max 6)
        for v in self.voices.iter_mut() {
            if v.active {
                let (vl, vr) = Self::step_note(v, wobble);
                l += vl;
                r += vr;
            }
        }
        if self.bass.active {
            let (bl, br) = Self::step_note(&mut self.bass, 1.0);
            l += bl;
            r += br;
        }

        // Lightweight procedural drums
        if self.kick.active {
            let t = self.kick.age;
            self.kick.age += 1.0 / SR_F;
            if t > 0.22 {
                self.kick.active = false;
            } else {
                let freq = 46.0 + 92.0 * (-t * 36.0).exp();
                self.kick.phase += TAU * freq / SR_F;
                let s = self.kick.phase.sin() * (-t * 15.0).exp() * self.kick.vel;
                l += s;
                r += s;
            }
        }
        if self.snare.active {
            let t = self.snare.age;
            self.snare.age += 1.0 / SR_F;
            if t > 0.14 {
                self.snare.active = false;
            } else {
                let w = self.rng.f32() * 2.0 - 1.0;
                self.snare.lp += 0.22 * (w - self.snare.lp);
                self.snare.phase += TAU * 195.0 / SR_F;
                let body = self.snare.phase.sin() * (-t * 42.0).exp() * 0.45;
                let brush = self.snare.lp * (-t * 24.0).exp() * 0.72;
                let s = (body + brush) * self.snare.vel;
                l += s * 0.96;
                r += s * 1.04;
            }
        }
        if self.hat.active {
            let t = self.hat.age;
            self.hat.age += 1.0 / SR_F;
            if t > 0.045 {
                self.hat.active = false;
            } else {
                let w = self.rng.f32() * 2.0 - 1.0;
                let hp = w - self.hat.hp_prev;
                self.hat.hp_prev = w * 0.85;
                let s = hp * (-t * 78.0).exp() * self.hat.vel;
                l += s * 1.08;
                r += s * 0.92;
            }
        }

        // Warm stereo tape delay / echo space
        let dl = self.delay_l[self.delay_pos_l];
        let dr = self.delay_r[self.delay_pos_r];
        self.delay_l[self.delay_pos_l] = (l + dr * 0.22).clamp(-1.5, 1.5);
        self.delay_r[self.delay_pos_r] = (r + dl * 0.22).clamp(-1.5, 1.5);
        self.delay_pos_l = (self.delay_pos_l + 1) % DELAY_LEN_L;
        self.delay_pos_r = (self.delay_pos_r + 1) % DELAY_LEN_R;

        let wet_l = self.lp_l.process(l + dl * 0.26);
        let wet_r = self.lp_r.process(r + dr * 0.26);

        (wet_l, wet_r)
    }
}
