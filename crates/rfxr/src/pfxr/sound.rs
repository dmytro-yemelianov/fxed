//! pfxr's 22-parameter sound definition.

#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

/// Whether a field is a continuous range or a discrete choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldKind {
    /// Continuous slider.
    Range,
    /// Discrete option set.
    Radio,
}

/// Metadata for one parameter, mirroring pfxr's `SOUND_SETTINGS`.
#[derive(Clone, Copy, Debug)]
pub struct Field {
    /// pfxr's camelCase name, used for URL and JSON interop.
    pub name: &'static str,
    /// Inclusive lower bound.
    pub min: f64,
    /// Inclusive upper bound.
    pub max: f64,
    /// UI step; determines rounding precision.
    pub step: f64,
    /// Value used when unspecified.
    pub default: f64,
    /// Range or radio.
    pub kind: FieldKind,
}

/// A pfxr sound: 22 parameters.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[allow(clippy::struct_excessive_bools)]
pub struct Sound {
    /// 0 sine, 1 sawtooth, 2 square, 3 triangle.
    pub wave_form: f64,
    /// Master gain, 0..1.
    pub volume: f64,
    /// Attack duration in seconds.
    pub attack_time: f64,
    /// Sustain duration in seconds.
    pub sustain_time: f64,
    /// Punch depth, 0..1.
    pub sustain_punch: f64,
    /// Decay duration in seconds.
    pub decay_time: f64,
    /// Base frequency in Hz.
    pub frequency: f64,
    /// Frequency change in Hz applied over `pitch_duration`.
    pub pitch_delta: f64,
    /// Fraction of the remaining time the pitch slide occupies.
    pub pitch_duration: f64,
    /// Fraction of total duration before the pitch slide begins.
    pub pitch_delay: f64,
    /// Vibrato LFO rate in Hz.
    pub vibrato_rate: f64,
    /// Vibrato depth in Hz.
    pub vibrato_depth: f64,
    /// Tremolo LFO rate in Hz.
    pub tremolo_rate: f64,
    /// Tremolo depth.
    pub tremolo_depth: f64,
    /// High-pass cutoff in Hz.
    pub high_pass_cutoff: f64,
    /// High-pass Q.
    pub high_pass_resonance: f64,
    /// Low-pass cutoff in Hz.
    pub low_pass_cutoff: f64,
    /// Low-pass Q.
    pub low_pass_resonance: f64,
    /// Phaser all-pass centre frequency in Hz.
    pub phaser_base_frequency: f64,
    /// Phaser LFO rate in Hz.
    pub phaser_lfo_frequency: f64,
    /// Phaser sweep depth in Hz.
    pub phaser_depth: f64,
    /// Waveshaper noise amount.
    pub noise_amount: f64,
}

impl Sound {
    /// Parameter metadata in pfxr's serialisation order.
    pub const FIELDS: [Field; 22] = [
        Field {
            name: "waveForm",
            min: 0.0,
            max: 3.0,
            step: 1.0,
            default: 0.0,
            kind: FieldKind::Radio,
        },
        Field {
            name: "volume",
            min: 0.0,
            max: 1.0,
            step: 0.01,
            default: 0.5,
            kind: FieldKind::Range,
        },
        Field {
            name: "attackTime",
            min: 0.0,
            max: 2.0,
            step: 0.01,
            default: 0.0,
            kind: FieldKind::Range,
        },
        Field {
            name: "sustainTime",
            min: 0.0,
            max: 2.0,
            step: 0.01,
            default: 0.07,
            kind: FieldKind::Range,
        },
        Field {
            name: "sustainPunch",
            min: 0.0,
            max: 1.0,
            step: 0.01,
            default: 0.0,
            kind: FieldKind::Range,
        },
        Field {
            name: "decayTime",
            min: 0.0,
            max: 2.0,
            step: 0.01,
            default: 0.3,
            kind: FieldKind::Range,
        },
        Field {
            name: "frequency",
            min: 0.0,
            max: 4000.0,
            step: 1.0,
            default: 700.0,
            kind: FieldKind::Range,
        },
        Field {
            name: "pitchDelta",
            min: -4000.0,
            max: 4000.0,
            step: 1.0,
            default: 0.0,
            kind: FieldKind::Range,
        },
        Field {
            name: "pitchDuration",
            min: 0.0,
            max: 1.0,
            step: 0.01,
            default: 1.0,
            kind: FieldKind::Range,
        },
        Field {
            name: "pitchDelay",
            min: 0.0,
            max: 1.0,
            step: 0.01,
            default: 0.0,
            kind: FieldKind::Range,
        },
        Field {
            name: "vibratoRate",
            min: 0.0,
            max: 70.0,
            step: 1.0,
            default: 0.0,
            kind: FieldKind::Range,
        },
        Field {
            name: "vibratoDepth",
            min: 0.0,
            max: 100.0,
            step: 1.0,
            default: 0.0,
            kind: FieldKind::Range,
        },
        Field {
            name: "tremoloRate",
            min: 0.0,
            max: 70.0,
            step: 1.0,
            default: 0.0,
            kind: FieldKind::Range,
        },
        Field {
            name: "tremoloDepth",
            min: 0.0,
            max: 1.0,
            step: 0.01,
            default: 0.0,
            kind: FieldKind::Range,
        },
        Field {
            name: "highPassCutoff",
            min: 0.0,
            max: 4000.0,
            step: 0.1,
            default: 0.0,
            kind: FieldKind::Range,
        },
        Field {
            name: "highPassResonance",
            min: 0.0,
            max: 30.0,
            step: 0.1,
            default: 0.0,
            kind: FieldKind::Range,
        },
        Field {
            name: "lowPassCutoff",
            min: 0.0,
            max: 4000.0,
            step: 0.1,
            default: 4000.0,
            kind: FieldKind::Range,
        },
        Field {
            name: "lowPassResonance",
            min: 0.0,
            max: 30.0,
            step: 0.1,
            default: 0.0,
            kind: FieldKind::Range,
        },
        Field {
            name: "phaserBaseFrequency",
            min: 0.0,
            max: 1000.0,
            step: 1.0,
            default: 100.0,
            kind: FieldKind::Range,
        },
        Field {
            name: "phaserLfoFrequency",
            min: 0.0,
            max: 200.0,
            step: 1.0,
            default: 50.0,
            kind: FieldKind::Range,
        },
        Field {
            name: "phaserDepth",
            min: 0.0,
            max: 1000.0,
            step: 1.0,
            default: 0.0,
            kind: FieldKind::Range,
        },
        Field {
            name: "noiseAmount",
            min: 0.0,
            max: 500.0,
            step: 1.0,
            default: 0.0,
            kind: FieldKind::Range,
        },
    ];

    /// Read a parameter by its index in [`Sound::FIELDS`].
    ///
    /// # Panics
    /// Panics if `index >= 22`.
    pub fn get(&self, index: usize) -> f64 {
        match index {
            0 => self.wave_form,
            1 => self.volume,
            2 => self.attack_time,
            3 => self.sustain_time,
            4 => self.sustain_punch,
            5 => self.decay_time,
            6 => self.frequency,
            7 => self.pitch_delta,
            8 => self.pitch_duration,
            9 => self.pitch_delay,
            10 => self.vibrato_rate,
            11 => self.vibrato_depth,
            12 => self.tremolo_rate,
            13 => self.tremolo_depth,
            14 => self.high_pass_cutoff,
            15 => self.high_pass_resonance,
            16 => self.low_pass_cutoff,
            17 => self.low_pass_resonance,
            18 => self.phaser_base_frequency,
            19 => self.phaser_lfo_frequency,
            20 => self.phaser_depth,
            21 => self.noise_amount,
            _ => panic!("field index out of range: {index}"),
        }
    }

    /// Write a parameter by its index in [`Sound::FIELDS`].
    ///
    /// # Panics
    /// Panics if `index >= 22`.
    pub fn set(&mut self, index: usize, value: f64) {
        match index {
            0 => self.wave_form = value,
            1 => self.volume = value,
            2 => self.attack_time = value,
            3 => self.sustain_time = value,
            4 => self.sustain_punch = value,
            5 => self.decay_time = value,
            6 => self.frequency = value,
            7 => self.pitch_delta = value,
            8 => self.pitch_duration = value,
            9 => self.pitch_delay = value,
            10 => self.vibrato_rate = value,
            11 => self.vibrato_depth = value,
            12 => self.tremolo_rate = value,
            13 => self.tremolo_depth = value,
            14 => self.high_pass_cutoff = value,
            15 => self.high_pass_resonance = value,
            16 => self.low_pass_cutoff = value,
            17 => self.low_pass_resonance = value,
            18 => self.phaser_base_frequency = value,
            19 => self.phaser_lfo_frequency = value,
            20 => self.phaser_depth = value,
            21 => self.noise_amount = value,
            _ => panic!("field index out of range: {index}"),
        }
    }

    /// Round every range field to the precision implied by its step.
    ///
    /// pfxr derives the decimal count from the step's textual form: step `1`
    /// gives 0 decimals, `0.1` gives 1, `0.01` gives 2.
    pub fn round_all(&mut self) {
        for (i, field) in Self::FIELDS.iter().enumerate() {
            if field.kind != FieldKind::Range {
                continue;
            }
            let decimals = decimals_for_step(field.step);
            let factor = libm::pow(10.0, f64::from(decimals));
            let rounded = libm::round(self.get(i) * factor) / factor;
            self.set(i, rounded);
        }
    }

    /// Total sound length in seconds.
    pub fn duration(&self) -> f64 {
        self.attack_time + self.sustain_time + self.decay_time
    }
}

/// Decimal places implied by a UI step value.
fn decimals_for_step(step: f64) -> i32 {
    if step >= 1.0 {
        0
    } else if step >= 0.1 {
        1
    } else {
        2
    }
}

impl Default for Sound {
    fn default() -> Self {
        let mut s = Self {
            wave_form: 0.0,
            volume: 0.0,
            attack_time: 0.0,
            sustain_time: 0.0,
            sustain_punch: 0.0,
            decay_time: 0.0,
            frequency: 0.0,
            pitch_delta: 0.0,
            pitch_duration: 0.0,
            pitch_delay: 0.0,
            vibrato_rate: 0.0,
            vibrato_depth: 0.0,
            tremolo_rate: 0.0,
            tremolo_depth: 0.0,
            high_pass_cutoff: 0.0,
            high_pass_resonance: 0.0,
            low_pass_cutoff: 0.0,
            low_pass_resonance: 0.0,
            phaser_base_frequency: 0.0,
            phaser_lfo_frequency: 0.0,
            phaser_depth: 0.0,
            noise_amount: 0.0,
        };
        for (i, field) in Self::FIELDS.iter().enumerate() {
            s.set(i, field.default);
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::{FieldKind, Sound};
    extern crate alloc;
    use alloc::vec::Vec;

    #[test]
    fn defaults_match_pfxr() {
        let s = Sound::default();
        assert!((s.volume - 0.5).abs() < f64::EPSILON);
        assert!((s.sustain_time - 0.07).abs() < f64::EPSILON);
        assert!((s.decay_time - 0.3).abs() < f64::EPSILON);
        assert!((s.frequency - 700.0).abs() < f64::EPSILON);
        assert!((s.pitch_duration - 1.0).abs() < f64::EPSILON);
        assert!((s.low_pass_cutoff - 4000.0).abs() < f64::EPSILON);
        assert!((s.phaser_base_frequency - 100.0).abs() < f64::EPSILON);
        assert!((s.phaser_lfo_frequency - 50.0).abs() < f64::EPSILON);
    }

    #[test]
    fn field_order_is_the_pfxr_serialisation_order() {
        let names: Vec<&str> = Sound::FIELDS.iter().map(|f| f.name).collect();
        assert_eq!(
            names,
            [
                "waveForm",
                "volume",
                "attackTime",
                "sustainTime",
                "sustainPunch",
                "decayTime",
                "frequency",
                "pitchDelta",
                "pitchDuration",
                "pitchDelay",
                "vibratoRate",
                "vibratoDepth",
                "tremoloRate",
                "tremoloDepth",
                "highPassCutoff",
                "highPassResonance",
                "lowPassCutoff",
                "lowPassResonance",
                "phaserBaseFrequency",
                "phaserLfoFrequency",
                "phaserDepth",
                "noiseAmount",
            ]
        );
    }

    #[test]
    fn get_and_set_round_trip_every_field() {
        let mut s = Sound::default();
        for i in 0..Sound::FIELDS.len() {
            s.set(i, 1.25);
            assert!((s.get(i) - 1.25).abs() < f64::EPSILON, "field {i} failed");
        }
    }

    #[test]
    fn round_all_uses_decimals_derived_from_step() {
        let mut s = Sound::default();
        s.frequency = 915.4829; // step 1   -> 0 decimals
        s.sustain_time = 0.14567; // step 0.01 -> 2 decimals
        s.low_pass_cutoff = 123.4567; // step 0.1 -> 1 decimal
        s.round_all();
        assert!((s.frequency - 915.0).abs() < f64::EPSILON);
        assert!((s.sustain_time - 0.15).abs() < f64::EPSILON);
        assert!((s.low_pass_cutoff - 123.5).abs() < f64::EPSILON);
    }

    #[test]
    fn duration_is_attack_plus_sustain_plus_decay() {
        let mut s = Sound::default();
        s.attack_time = 0.1;
        s.sustain_time = 0.2;
        s.decay_time = 0.3;
        assert!((s.duration() - 0.6).abs() < 1e-12);
    }

    #[test]
    fn wave_form_is_a_radio_field() {
        assert!(matches!(Sound::FIELDS[0].kind, FieldKind::Radio));
        assert!(matches!(Sound::FIELDS[1].kind, FieldKind::Range));
    }
}
