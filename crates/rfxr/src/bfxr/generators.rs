//! Sound generators for bfxr.

#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::unreadable_literal,
    clippy::too_many_lines,
    clippy::excessive_precision
)]

use crate::bfxr::sound::BfxrSound;
use crate::core::Prng;

/// The standard bfxr generators.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Generator {
    /// Coin pickup generator.
    PickupCoin,
    /// Laser beam generator.
    Laser,
    /// Explosion generator.
    Explosion,
    /// Powerup generator.
    Powerup,
    /// Hit / hurt impact generator.
    Hit,
    /// Jump generator.
    Jump,
    /// Blip / select generator.
    Blip,
    /// Fully random parameter generator.
    Random,
}

impl Generator {
    /// All bfxr generators.
    pub const ALL: [Generator; 8] = [
        Generator::PickupCoin,
        Generator::Laser,
        Generator::Explosion,
        Generator::Powerup,
        Generator::Hit,
        Generator::Jump,
        Generator::Blip,
        Generator::Random,
    ];

    /// Display name of the generator.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::PickupCoin => "PICKUP",
            Self::Laser => "LASER",
            Self::Explosion => "EXPLOSION",
            Self::Powerup => "POWERUP",
            Self::Hit => "HIT",
            Self::Jump => "JUMP",
            Self::Blip => "BLIP",
            Self::Random => "RANDOM",
        }
    }
}

/// Generate a sound using the specified generator and seed.
#[must_use]
pub fn sound_from_generator(generator: Generator, seed: u32) -> BfxrSound {
    let mut rng = Prng::new(seed);
    let mut s = BfxrSound::default();

    match generator {
        Generator::PickupCoin => {
            let variety_r = rng.next_unit_f64() * 2.0;
            if variety_r <= 1.0 {
                // Coin variety
                let _mv = rng.next_unit_f64();
                let _wt = rng.next_unit_f64();
                let _at = rng.next_unit_f64();
                s.sustain_time =
                    0.016874472672728978 + rng.next_unit_f64() * (0.10333 - 0.016874472672728978);
                s.sustain_punch = 0.30333 + rng.next_unit_f64() * (0.60333 - 0.30333);
                s.decay_time =
                    0.16312552732727104 + rng.next_unit_f64() * (0.50333 - 0.16312552732727104);
                let _ca = rng.next_unit_f64();
                s.frequency_start = 0.4 + rng.next_unit_f64() * (0.9 - 0.4);
                let _min_f = rng.next_unit_f64();
                let _f_slide = rng.next_unit_f64();
                let _f_acc = rng.next_unit_f64();
                let _vib_d = rng.next_unit_f64();
                let _vib_s = rng.next_unit_f64();
                let _over = rng.next_unit_f64();
                let _over_f = rng.next_unit_f64();
                let _pj_s = rng.next_unit_f64();
                let _pj_a = rng.next_unit_f64();
                let _pj_o = rng.next_unit_f64();
                let _pj2_a = rng.next_unit_f64();
                let _pj2_o = rng.next_unit_f64();
                let _sq_d = rng.next_unit_f64();
                let _duty_s = rng.next_unit_f64();
                let _rep_s = rng.next_unit_f64();
                let _fl_o = rng.next_unit_f64();
                let _fl_s = rng.next_unit_f64();
                let _lp_c = rng.next_unit_f64();
                let _lp_cs = rng.next_unit_f64();
                let _lp_r = rng.next_unit_f64();
                let _hp_c = rng.next_unit_f64();
                let _hp_cs = rng.next_unit_f64();
                let _bc = rng.next_unit_f64();
                let _bcs = rng.next_unit_f64();
                s.master_volume = 0.85185;
                s.wave_type = 0;
            } else {
                // Coin2 variety
                let _mv = rng.next_unit_f64();
                let waves = [0, 2, 4, 1, 7, 11, 5, 10];
                let idx = (rng.next_unit_f64() * 8.0) as usize % 8;
                s.wave_type = waves[idx];
                let _at = rng.next_unit_f64();
                s.sustain_time =
                    0.016874472672728978 + rng.next_unit_f64() * (0.10333 - 0.016874472672728978);
                s.sustain_punch = 0.30333 + rng.next_unit_f64() * (0.60333 - 0.30333);
                s.decay_time =
                    0.16312552732727104 + rng.next_unit_f64() * (0.50333 - 0.16312552732727104);
                let _ca = rng.next_unit_f64();
                s.frequency_start = 0.4 + rng.next_unit_f64() * (0.9 - 0.4);
                let _min_f = rng.next_unit_f64();
                s.frequency_slide = rng.next_unit_f64() * 0.05333;
                s.frequency_acceleration = rng.next_unit_f64() * 0.09333;
                let _vib_d = rng.next_unit_f64();
                let _vib_s = rng.next_unit_f64();
                let _over = rng.next_unit_f64();
                let _over_f = rng.next_unit_f64();
                let _pj_s = rng.next_unit_f64();
                let min_pj = 0.34667_f64.min(0.38667);
                let max_pj = 0.34667_f64.max(0.38667);
                s.pitch_jump_amount = min_pj + rng.next_unit_f64() * (max_pj - min_pj);
                let min_pjo = 0.32667_f64.min(0.29333);
                let max_pjo = 0.32667_f64.max(0.29333);
                s.pitch_jump_onset_percent = min_pjo + rng.next_unit_f64() * (max_pjo - min_pjo);
                let _pj2_a = rng.next_unit_f64();
                let _pj2_o = rng.next_unit_f64();
                let _sq_d = rng.next_unit_f64();
                let _duty_s = rng.next_unit_f64();
                let _rep_s = rng.next_unit_f64();
                let _fl_o = rng.next_unit_f64();
                let _fl_s = rng.next_unit_f64();
                let _lp_c = rng.next_unit_f64();
                let _lp_cs = rng.next_unit_f64();
                let _lp_r = rng.next_unit_f64();
                let _hp_c = rng.next_unit_f64();
                let _hp_cs = rng.next_unit_f64();
                let _bc = rng.next_unit_f64();
                let _bcs = rng.next_unit_f64();
                s.master_volume = 0.85185;
            }
        }
        Generator::Laser => {
            s.wave_type = (rng.next_unit_f64() * 3.0) as u8;
            if s.wave_type == 2 && rng.next_unit_f64() < 0.5 {
                s.wave_type = (rng.next_unit_f64() * 2.0) as u8;
            }

            if rng.next_unit_f64() < 0.33 {
                s.frequency_start = 0.1 + rng.next_unit_f64() * 0.5;
                s.min_frequency_relative_to_starting_frequency = rng.next_unit_f64() * 0.1;
                s.frequency_slide = -0.35 - rng.next_unit_f64() * 0.3;
            } else {
                s.frequency_start = 0.5 + rng.next_unit_f64() * 0.5;
                s.min_frequency_relative_to_starting_frequency =
                    (s.frequency_start - 0.2 - rng.next_unit_f64() * 0.6).max(0.2);
                s.frequency_slide = -0.15 - rng.next_unit_f64() * 0.2;
            }

            if s.frequency_start < 0.15 {
                s.min_frequency_relative_to_starting_frequency = 0.0;
                s.frequency_slide = -0.1 - rng.next_unit_f64() * 0.1;
            }

            if rng.next_unit_f64() < 0.5 {
                s.square_duty = rng.next_unit_f64() * 0.5;
                s.duty_sweep = rng.next_unit_f64() * 0.2;
            } else {
                s.square_duty = 0.4 + rng.next_unit_f64() * 0.5;
                s.duty_sweep = -rng.next_unit_f64() * 0.7;
            }

            s.sustain_time = 0.1 + rng.next_unit_f64() * 0.2;
            s.decay_time = rng.next_unit_f64() * 0.4;
            if rng.next_unit_f64() < 0.5 {
                s.sustain_punch = rng.next_unit_f64() * 0.3;
            }

            if rng.next_unit_f64() < 0.33 {
                s.flanger_offset = rng.next_unit_f64() * 0.2;
                s.flanger_sweep = -rng.next_unit_f64() * 0.2;
            }

            if rng.next_unit_f64() < 0.5 {
                s.hp_filter_cutoff = rng.next_unit_f64() * 0.3;
            }
        }
        Generator::Explosion => {
            s.wave_type = if rng.next_unit_f64() < 0.5 { 3 } else { 9 };

            if rng.next_unit_f64() < 0.5 {
                s.frequency_start = 0.1 + rng.next_unit_f64() * 0.4;
                s.frequency_slide = -0.1 + rng.next_unit_f64() * 0.4;
            } else {
                s.frequency_start = 0.2 + rng.next_unit_f64() * 0.7;
                s.frequency_slide = -0.2 - rng.next_unit_f64() * 0.2;
            }

            s.frequency_start *= s.frequency_start;

            if rng.next_unit_f64() < 0.2 {
                s.frequency_slide = 0.0;
            }
            if rng.next_unit_f64() < 0.33 {
                s.repeat_speed = 0.3 + rng.next_unit_f64() * 0.5;
            }

            s.sustain_time = 0.1 + rng.next_unit_f64() * 0.3;
            s.decay_time = rng.next_unit_f64() * 0.5;
            s.sustain_punch = 0.2 + rng.next_unit_f64() * 0.6;

            if rng.next_unit_f64() < 0.5 {
                s.flanger_offset = -0.3 + rng.next_unit_f64() * 0.9;
                s.flanger_sweep = -rng.next_unit_f64() * 0.3;
            }

            if rng.next_unit_f64() < 0.33 {
                s.pitch_jump_repeat_speed = 0.6 + rng.next_unit_f64() * 0.3;
                s.pitch_jump_amount = 0.8 - rng.next_unit_f64() * 1.6;
            }
        }
        Generator::Powerup => {
            if rng.next_unit_f64() < 0.5 {
                s.wave_type = 1;
            } else {
                s.square_duty = rng.next_unit_f64() * 0.6;
            }

            if rng.next_unit_f64() < 0.5 {
                s.frequency_start = 0.2 + rng.next_unit_f64() * 0.3;
                s.frequency_slide = 0.1 + rng.next_unit_f64() * 0.4;
                s.repeat_speed = 0.4 + rng.next_unit_f64() * 0.4;
            } else {
                s.frequency_start = 0.2 + rng.next_unit_f64() * 0.3;
                s.frequency_slide = 0.05 + rng.next_unit_f64() * 0.2;
                if rng.next_unit_f64() < 0.5 {
                    s.vibrato_depth = rng.next_unit_f64() * 0.7;
                    s.vibrato_speed = rng.next_unit_f64() * 0.6;
                }
            }

            s.sustain_time = rng.next_unit_f64() * 0.4;
            s.decay_time = 0.1 + rng.next_unit_f64() * 0.4;
        }
        Generator::Hit => {
            let waves = [3, 9, 1, 0, 11];
            let idx = (rng.next_unit_f64() * 5.0) as usize;
            s.wave_type = waves[idx];
            if s.wave_type == 0 {
                s.square_duty = rng.next_unit_f64() * 0.6;
            }

            s.frequency_start = 0.2 + rng.next_unit_f64() * 0.6;
            s.frequency_slide = -0.3 - rng.next_unit_f64() * 0.4;

            s.sustain_time = rng.next_unit_f64() * 0.1;
            s.decay_time = 0.1 + rng.next_unit_f64() * 0.2;

            if rng.next_unit_f64() < 0.5 {
                s.hp_filter_cutoff = rng.next_unit_f64() * 0.3;
            }
        }
        Generator::Jump => {
            let waves = [0, 1, 10];
            let idx = (rng.next_unit_f64() * 3.0) as usize;
            s.wave_type = waves[idx];
            s.square_duty = rng.next_unit_f64() * 0.6;
            s.frequency_start = 0.3 + rng.next_unit_f64() * 0.3;
            s.frequency_slide = 0.1 + rng.next_unit_f64() * 0.2;

            s.sustain_time = 0.1 + rng.next_unit_f64() * 0.3;
            s.decay_time = 0.1 + rng.next_unit_f64() * 0.2;

            if rng.next_unit_f64() < 0.5 {
                s.hp_filter_cutoff = rng.next_unit_f64() * 0.3;
            }
            if rng.next_unit_f64() < 0.5 {
                s.lp_filter_cutoff = 1.0 - rng.next_unit_f64() * 0.6;
            }
        }
        Generator::Blip => {
            let waves = [0, 1, 10, 7];
            let idx = (rng.next_unit_f64() * 4.0) as usize;
            s.wave_type = waves[idx];
            if s.wave_type == 0 {
                s.square_duty = rng.next_unit_f64() * 0.6;
            }

            s.frequency_start = 0.2 + rng.next_unit_f64() * 0.4;
            s.sustain_time = 0.1 + rng.next_unit_f64() * 0.1;
            s.decay_time = rng.next_unit_f64() * 0.2;
            s.hp_filter_cutoff = 0.1;
        }
        Generator::Random => {
            s.frequency_start = rng.next_unit_f64();
            s.frequency_slide = rng.next_unit_f64() * 2.0 - 1.0;
            s.sustain_time = rng.next_unit_f64() * 0.5;
            s.decay_time = rng.next_unit_f64() * 0.5;
            s.wave_type = (rng.next_unit_f64() * 12.0) as u8;
        }
    }

    s
}
