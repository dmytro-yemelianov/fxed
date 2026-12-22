//! bfxr's 32-parameter sound definition.

#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::module_name_repetitions
)]

/// 32 parameters controlling the bfxr synthesis engine.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BfxrSound {
    /// Overall volume of the sound.
    pub master_volume: f64,
    /// Waveform index (0..=11).
    pub wave_type: u8,
    /// Volume envelope attack time.
    pub attack_time: f64,
    /// Volume envelope sustain time.
    pub sustain_time: f64,
    /// Volume envelope sustain punch.
    pub sustain_punch: f64,
    /// Volume envelope decay time.
    pub decay_time: f64,
    /// Dynamic compression amount.
    pub compression_amount: f64,
    /// Base frequency.
    pub frequency_start: f64,
    /// Frequency slide rate.
    pub frequency_slide: f64,
    /// Frequency acceleration (delta slide).
    pub frequency_acceleration: f64,
    /// Cutoff frequency relative to starting frequency.
    pub min_frequency_relative_to_starting_frequency: f64,
    /// Vibrato depth.
    pub vibrato_depth: f64,
    /// Vibrato speed.
    pub vibrato_speed: f64,
    /// Pitch jump repeat speed.
    pub pitch_jump_repeat_speed: f64,
    /// Pitch jump amount 1.
    pub pitch_jump_amount: f64,
    /// Pitch jump onset 1.
    pub pitch_jump_onset_percent: f64,
    /// Pitch jump amount 2.
    pub pitch_jump_2_amount: f64,
    /// Pitch jump onset 2.
    pub pitch_jump_onset2_percent: f64,
    /// Harmonics / overtone count.
    pub overtones: f64,
    /// Overtone falloff rate.
    pub overtone_falloff: f64,
    /// Square duty cycle.
    pub square_duty: f64,
    /// Duty sweep rate.
    pub duty_sweep: f64,
    /// Note repeat speed.
    pub repeat_speed: f64,
    /// Flanger offset.
    pub flanger_offset: f64,
    /// Flanger sweep rate.
    pub flanger_sweep: f64,
    /// Low-pass filter cutoff frequency.
    pub lp_filter_cutoff: f64,
    /// Low-pass filter cutoff sweep rate.
    pub lp_filter_cutoff_sweep: f64,
    /// Low-pass filter resonance.
    pub lp_filter_resonance: f64,
    /// High-pass filter cutoff frequency.
    pub hp_filter_cutoff: f64,
    /// High-pass filter cutoff sweep rate.
    pub hp_filter_cutoff_sweep: f64,
    /// Bitcrush sample reduction amount.
    pub bit_crush: f64,
    /// Bitcrush sweep rate.
    pub bit_crush_sweep: f64,
}

impl Default for BfxrSound {
    fn default() -> Self {
        Self {
            master_volume: 0.5,
            wave_type: 0,
            attack_time: 0.0,
            sustain_time: 0.3,
            sustain_punch: 0.0,
            decay_time: 0.4,
            compression_amount: 0.0,
            frequency_start: 0.3,
            frequency_slide: 0.0,
            frequency_acceleration: 0.0,
            min_frequency_relative_to_starting_frequency: 0.0,
            vibrato_depth: 0.0,
            vibrato_speed: 0.0,
            pitch_jump_repeat_speed: 0.0,
            pitch_jump_amount: 0.0,
            pitch_jump_onset_percent: 0.0,
            pitch_jump_2_amount: 0.0,
            pitch_jump_onset2_percent: 0.0,
            overtones: 0.0,
            overtone_falloff: 0.0,
            square_duty: 0.0,
            duty_sweep: 0.0,
            repeat_speed: 0.0,
            flanger_offset: 0.0,
            flanger_sweep: 0.0,
            lp_filter_cutoff: 1.0,
            lp_filter_cutoff_sweep: 0.0,
            lp_filter_resonance: 0.0,
            hp_filter_cutoff: 0.0,
            hp_filter_cutoff_sweep: 0.0,
            bit_crush: 0.0,
            bit_crush_sweep: 0.0,
        }
    }
}

impl BfxrSound {
    /// Calculate total envelope duration in seconds.
    #[must_use]
    pub fn duration(&self) -> f64 {
        let envelope_length0 = self.attack_time * self.attack_time * 100_000.0;
        let envelope_length1 =
            self.sustain_time.max(0.01) * self.sustain_time.max(0.01) * 100_000.0;
        let envelope_length2 = self.decay_time * self.decay_time * 100_000.0 + 10.0;
        (envelope_length0 + envelope_length1 + envelope_length2) / 44_100.0
    }
}
