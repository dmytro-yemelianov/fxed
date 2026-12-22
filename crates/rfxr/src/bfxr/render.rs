//! Offline DSP synthesizer loop for bfxr.

#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::module_name_repetitions,
    clippy::too_many_lines,
    clippy::unreadable_literal,
    clippy::similar_names,
    clippy::excessive_precision,
    clippy::approx_constant,
    clippy::float_cmp,
    clippy::cast_lossless,
    clippy::semicolon_if_nothing_returned
)]

use alloc::vec;
use alloc::vec::Vec;

use crate::bfxr::sound::BfxrSound;
use crate::bfxr::waves::{AKWF_FMSYNTH, AKWF_ORGAN, AKWF_VOICE};
use crate::core::{Buffer, Prng};

const SAMPLE_RATE: f64 = 44100.0;

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Render a bfxr sound to a mono sample buffer using the provided PRNG.
#[must_use]
pub fn render(sound: &BfxrSound, rng: &mut Prng) -> Buffer {
    let mut s = sound.clone();
    if s.sustain_time < 0.01 {
        s.sustain_time = 0.01;
    }

    let master_volume = s.master_volume * s.master_volume;
    let wave_type = (s.wave_type as usize).min(11);
    let sustain_punch = s.sustain_punch;
    let min_frequency = s.min_frequency_relative_to_starting_frequency;

    let envelope_length0 = s.attack_time * s.attack_time * 100000.0;
    let envelope_length1 = s.sustain_time * s.sustain_time * 100000.0;
    let envelope_length2 = s.decay_time * s.decay_time * 100000.0 + 10.0;
    let envelope_full_length_samples = envelope_length0 + envelope_length1 + envelope_length2;

    let total_samples = envelope_full_length_samples as usize;
    let mut samples: Vec<f32> = vec![0.0; total_samples];

    let frequency_period_samples_init = 100.0 / (s.frequency_start * s.frequency_start + 0.001);
    let minimum_frequency =
        libm::pow(s.min_frequency_relative_to_starting_frequency, 0.4) * s.frequency_start;
    let frequency_max_period_samples = 100.0 / (minimum_frequency * minimum_frequency + 0.001);

    let mut frequency_period_samples = frequency_period_samples_init;
    let mut slide = 1.0 + s.frequency_slide * s.frequency_slide * s.frequency_slide * 0.001;
    let frequency_acceleration =
        s.frequency_acceleration * s.frequency_acceleration * s.frequency_acceleration * 0.000001;

    let square_duty_init = 0.5 - s.square_duty * 0.5;
    let duty_sweep = -s.duty_sweep * 0.00005;

    let mut square_duty = square_duty_init;

    let vibrato_speed = s.vibrato_speed * s.vibrato_speed * 0.01;
    let vibrato_amplitude = s.vibrato_depth * 0.5;
    let mut vibrato_phase = 0.0;

    let overtones = (s.overtones * 10.0) as usize;
    let overtone_falloff = s.overtone_falloff;

    let compression_factor = 1.0 / (1.0 + 4.0 * s.compression_amount);

    let filters = s.lp_filter_cutoff != 1.0 || s.hp_filter_cutoff != 0.0;
    let mut lp_filter_cutoff = s.lp_filter_cutoff * s.lp_filter_cutoff * s.lp_filter_cutoff * 0.1;
    let lp_filter_delta_cutoff = 1.0
        + s.lp_filter_cutoff_sweep * s.lp_filter_cutoff_sweep * s.lp_filter_cutoff_sweep * 0.0001;
    let lp_filter_damping = 5.0 / (1.0 + s.lp_filter_resonance * s.lp_filter_resonance * 20.0)
        * (0.01 + lp_filter_cutoff);
    let lp_filter_damping = lp_filter_damping.min(0.8);
    let lp_filter_on = s.lp_filter_cutoff != 1.0;

    let mut hp_filter_cutoff = s.hp_filter_cutoff * s.hp_filter_cutoff * 0.1;
    let hp_filter_delta_cutoff = 1.0
        + s.hp_filter_cutoff_sweep * s.hp_filter_cutoff_sweep * s.hp_filter_cutoff_sweep * 0.0003;

    let flanger = s.flanger_offset != 0.0 || s.flanger_sweep != 0.0;
    let mut flanger_offset = s.flanger_offset * s.flanger_offset * s.flanger_offset * 1020.0;
    if s.flanger_offset < 0.0 {
        flanger_offset = -flanger_offset;
    }
    let flanger_delta_offset = s.flanger_sweep * s.flanger_sweep * s.flanger_sweep * 0.2;
    let mut flanger_buffer = [0.0_f32; 1024];
    let mut flanger_pos: usize = 0;

    let mut noise_buffer = [0.0_f32; 32];
    for slot in &mut noise_buffer {
        *slot = (rng.next_unit_f64() * 2.0 - 1.0) as f32;
    }
    let mut lo_res_noise_buffer = [0.0_f32; 32];
    for i in 0..32 {
        lo_res_noise_buffer[i] = if i % 8 == 0 {
            (rng.next_unit_f64() * 2.0 - 1.0) as f32
        } else {
            lo_res_noise_buffer[i - 1]
        };
    }

    let mut one_bit_noise_state: u32 = 1 << 14;
    let mut one_bit_noise: f32 = 0.0;

    let repeat_length_samples = lerp(
        envelope_full_length_samples,
        SAMPLE_RATE / 50.0,
        s.repeat_speed,
    ) + 32.0;

    let pitch_jump_window_size_samples = if s.pitch_jump_repeat_speed > 0.0 {
        lerp(
            envelope_full_length_samples,
            SAMPLE_RATE / 50.0,
            s.pitch_jump_repeat_speed,
        ) + 32.0
    } else {
        envelope_full_length_samples
    };

    let pitch_jump_amount = if s.pitch_jump_amount > 0.0 {
        1.0 - s.pitch_jump_amount * s.pitch_jump_amount * 0.9
    } else {
        1.0 + s.pitch_jump_amount * s.pitch_jump_amount * 10.0
    };
    let pitch_jump_2_amount = if s.pitch_jump_2_amount > 0.0 {
        1.0 - s.pitch_jump_2_amount * s.pitch_jump_2_amount * 0.9
    } else {
        1.0 + s.pitch_jump_2_amount * s.pitch_jump_2_amount * 10.0
    };

    let pitch_jump_timestamp_sample = if s.pitch_jump_onset_percent == 1.0 {
        0.0
    } else {
        s.pitch_jump_onset_percent * pitch_jump_window_size_samples + 32.0
    };
    let pitch_jump_2_timestamp_sample = if s.pitch_jump_onset2_percent == 1.0 {
        0.0
    } else {
        s.pitch_jump_onset2_percent * pitch_jump_window_size_samples + 32.0
    };

    let mut bitcrush_freq = 1.0 - s.bit_crush * s.bit_crush * s.bit_crush * 0.99;
    let bitcrush_freq_sweep = -s.bit_crush_sweep / envelope_full_length_samples;
    let mut bitcrush_phase = 0.0_f64;
    let mut bitcrush_last = 0.0_f64;

    let mut envelope_stage = 0;
    let mut envelope_time = 0.0_f64;
    let mut attack_length_samples = envelope_length0;
    let mut envelope_volume;

    let envelope_over_length0 = 1.0 / envelope_length0;
    let envelope_over_length1 = 1.0 / envelope_length1;
    let envelope_over_length2 = 1.0 / envelope_length2;

    let mut lp_filter_pos = 0.0_f64;
    let mut lp_filter_delta_pos = 0.0_f64;
    let mut hp_filter_pos = 0.0_f64;
    let mut phase = 0.0_f64;

    let mut repeat_timestamp_samples = 0.0_f64;
    let mut pitch_jump_current_timestamp_samples = 0.0_f64;

    let mut pitch_jump_reached = false;
    let mut pitch_jump_2_reached = false;
    let mut muted = false;
    let mut last_nonzero = 0;

    for i in 0..total_samples {
        if muted {
            samples.truncate(i);
            break;
        }

        repeat_timestamp_samples += 1.0;
        if s.repeat_speed > 0.0 && repeat_timestamp_samples >= repeat_length_samples {
            repeat_timestamp_samples = 0.0;
            frequency_period_samples = frequency_period_samples_init;
            slide = 1.0 + s.frequency_slide * s.frequency_slide * s.frequency_slide * 0.001;
            square_duty = square_duty_init;
        }

        pitch_jump_current_timestamp_samples += 1.0;
        if s.pitch_jump_repeat_speed > 0.0
            && pitch_jump_current_timestamp_samples >= pitch_jump_window_size_samples
        {
            pitch_jump_current_timestamp_samples = 0.0;
            if pitch_jump_reached {
                frequency_period_samples /= pitch_jump_amount;
                pitch_jump_reached = false;
            }
            if pitch_jump_2_reached {
                frequency_period_samples /= pitch_jump_2_amount;
                pitch_jump_2_reached = false;
            }
        }

        if !pitch_jump_reached
            && pitch_jump_current_timestamp_samples >= pitch_jump_timestamp_sample
        {
            pitch_jump_reached = true;
            frequency_period_samples *= pitch_jump_amount;
        }
        if !pitch_jump_2_reached
            && pitch_jump_current_timestamp_samples >= pitch_jump_2_timestamp_sample
        {
            pitch_jump_2_reached = true;
            frequency_period_samples *= pitch_jump_2_amount;
        }

        slide += frequency_acceleration;
        frequency_period_samples *= slide;

        if frequency_period_samples > frequency_max_period_samples {
            frequency_period_samples = frequency_max_period_samples;
            if min_frequency > 0.0 {
                muted = true;
            }
        }

        let mut period_temp = frequency_period_samples;
        if vibrato_amplitude > 0.0 {
            vibrato_phase += vibrato_speed;
            period_temp =
                frequency_period_samples * (1.0 + libm::sin(vibrato_phase) * vibrato_amplitude);
        }
        let period_temp = (period_temp as i32).max(8) as f64;

        if wave_type == 0 {
            square_duty += duty_sweep;
            if square_duty < 0.0 {
                square_duty = 0.001;
            } else if square_duty > 0.5 {
                square_duty = 0.5;
            }
        }

        envelope_time += 1.0;
        if envelope_time > attack_length_samples {
            envelope_time = 0.0;
            envelope_stage += 1;
            match envelope_stage {
                1 => attack_length_samples = envelope_length1,
                2 => attack_length_samples = envelope_length2,
                _ => {}
            }
        }

        match envelope_stage {
            0 => envelope_volume = envelope_time * envelope_over_length0,
            1 => {
                envelope_volume =
                    1.0 + (1.0 - envelope_time * envelope_over_length1) * 2.0 * sustain_punch
            }
            2 => envelope_volume = 1.0 - envelope_time * envelope_over_length2,
            _ => {
                samples.truncate(i);
                break;
            }
        }

        let mut flanger_int = 0usize;
        if flanger {
            flanger_offset += flanger_delta_offset;
            flanger_int = (flanger_offset as i32).abs().min(1023) as usize;
        }

        if filters && hp_filter_delta_cutoff != 0.0 {
            hp_filter_cutoff *= hp_filter_delta_cutoff;
            hp_filter_cutoff = hp_filter_cutoff.clamp(0.00001, 0.1);
        }

        let mut super_sample = 0.0_f64;
        for _ in 0..8 {
            phase += 1.0;
            if phase >= period_temp {
                phase -= period_temp;
                match wave_type {
                    3 => {
                        for slot in &mut noise_buffer {
                            *slot = (rng.next_unit_f64() * 2.0 - 1.0) as f32;
                        }
                    }
                    6 => {
                        for k in 0..32 {
                            lo_res_noise_buffer[k] = if k % 8 == 0 {
                                (rng.next_unit_f64() * 2.0 - 1.0) as f32
                            } else {
                                lo_res_noise_buffer[k - 1]
                            };
                        }
                    }
                    9 => {
                        let feed_bit = ((one_bit_noise_state >> 1) & 1) ^ (one_bit_noise_state & 1);
                        one_bit_noise_state = (one_bit_noise_state >> 1) | (feed_bit << 14);
                        one_bit_noise = (!one_bit_noise_state & 1) as f32 - 0.5;
                    }
                    _ => {}
                }
            }

            let mut sample = 0.0_f64;
            let mut overtone_strength = 1.0_f64;
            for k in 0..=overtones {
                let temp_phase = (phase * (k + 1) as f64) % period_temp;
                let wave_sample = match wave_type {
                    0 => {
                        if (temp_phase / period_temp) < square_duty {
                            0.5
                        } else {
                            -0.5
                        }
                    }
                    1 => 1.0 - (temp_phase / period_temp) * 2.0,
                    2 => {
                        let pos = temp_phase / period_temp;
                        let pos = if pos > 0.5 {
                            (pos - 1.0) * 6.283_185_31
                        } else {
                            pos * 6.283_185_31
                        };
                        let ts = if pos < 0.0 {
                            1.273_239_54 * pos + 0.405_284_735 * pos * pos
                        } else {
                            1.273_239_54 * pos - 0.405_284_735 * pos * pos
                        };
                        if ts < 0.0 {
                            0.225 * (ts * -ts - ts) + ts
                        } else {
                            0.225 * (ts * ts - ts) + ts
                        }
                    }
                    3 => f64::from(noise_buffer[((temp_phase * 32.0 / period_temp) as usize) % 32]),
                    4 => libm::fabs(1.0 - (temp_phase / period_temp) * 2.0) - 1.0,
                    5 => {
                        let idx = ((temp_phase * 256.0 / period_temp) as usize) % 256;
                        (f64::from(AKWF_ORGAN[idx]) / 32768.0) - 1.0
                    }
                    6 => libm::tan(3.141_592_653_589_793 * temp_phase / period_temp),
                    7 => {
                        let pos = temp_phase / period_temp;
                        let pos = if pos > 0.5 {
                            (pos - 1.0) * 6.283_185_31
                        } else {
                            pos * 6.283_185_31
                        };
                        let ts = if pos < 0.0 {
                            1.273_239_54 * pos + 0.405_284_735 * pos * pos
                        } else {
                            1.273_239_54 * pos - 0.405_284_735 * pos * pos
                        };
                        let val0 = 0.75
                            * if ts < 0.0 {
                                0.225 * (ts * -ts - ts) + ts
                            } else {
                                0.225 * (ts * ts - ts) + ts
                            };

                        let pos2 = ((temp_phase * 20.0) % period_temp) / period_temp;
                        let pos2 = if pos2 > 0.5 {
                            (pos2 - 1.0) * 6.283_185_31
                        } else {
                            pos2 * 6.283_185_31
                        };
                        let ts2 = if pos2 < 0.0 {
                            1.273_239_54 * pos2 + 0.405_284_735 * pos2 * pos2
                        } else {
                            1.273_239_54 * pos2 - 0.405_284_735 * pos2 * pos2
                        };
                        let val1 = 0.25
                            * if ts2 < 0.0 {
                                0.225 * (ts2 * -ts2 - ts2) + ts2
                            } else {
                                0.225 * (ts2 * ts2 - ts2) + ts2
                            };
                        val0 + val1
                    }
                    8 => {
                        let amp = temp_phase / period_temp;
                        libm::fabs(1.0 - amp * amp * 2.0) - 1.0
                    }
                    9 => f64::from(one_bit_noise),
                    10 => {
                        let idx = ((temp_phase * 256.0 / period_temp) as usize) % 256;
                        (f64::from(AKWF_FMSYNTH[idx]) / 32768.0) - 1.0
                    }
                    11 => {
                        let idx = ((temp_phase * 256.0 / period_temp) as usize) % 256;
                        (f64::from(AKWF_VOICE[idx]) / 32768.0) - 1.0
                    }
                    _ => 0.0,
                };
                sample += overtone_strength * wave_sample;
                overtone_strength *= 1.0 - overtone_falloff;
            }

            if filters {
                let lp_filter_old_pos = lp_filter_pos;
                lp_filter_cutoff *= lp_filter_delta_cutoff;
                lp_filter_cutoff = lp_filter_cutoff.clamp(0.0, 0.1);

                if lp_filter_on {
                    lp_filter_delta_pos += (sample - lp_filter_pos) * lp_filter_cutoff;
                    lp_filter_delta_pos *= lp_filter_damping;
                } else {
                    lp_filter_pos = sample;
                    lp_filter_delta_pos = 0.0;
                }

                lp_filter_pos += lp_filter_delta_pos;
                hp_filter_pos += lp_filter_pos - lp_filter_old_pos;
                hp_filter_pos *= 1.0 - hp_filter_cutoff;
                sample = hp_filter_pos;
            }

            if flanger {
                flanger_buffer[flanger_pos & 1023] = sample as f32;
                let idx = (flanger_pos + 1024 - flanger_int) & 1023;
                sample += f64::from(flanger_buffer[idx]);
                flanger_pos = (flanger_pos + 1) & 1023;
            }

            super_sample += sample;
        }

        super_sample = super_sample.clamp(-8.0, 8.0);

        bitcrush_phase += bitcrush_freq;
        if bitcrush_phase > 1.0 {
            bitcrush_phase = 0.0;
            bitcrush_last = super_sample;
        }
        let multiplier = lerp(1.0, 50.0 * bitcrush_freq, libm::sqrt(bitcrush_freq));
        bitcrush_freq = (bitcrush_freq + multiplier * bitcrush_freq_sweep).clamp(0.00001, 1.0);
        super_sample = bitcrush_last;

        super_sample = master_volume * envelope_volume * super_sample * 0.125;

        if super_sample > 0.0 {
            super_sample = libm::pow(super_sample, compression_factor);
        } else {
            super_sample = -libm::pow(-super_sample, compression_factor);
        }

        if libm::fabs(super_sample) > 0.002 {
            last_nonzero = i;
        }

        samples[i] = super_sample.clamp(-1.0, 1.0) as f32;
    }

    if last_nonzero < samples.len().saturating_sub(1) {
        let keep = (last_nonzero + 1).max(10).min(samples.len());
        samples.truncate(keep);
    }

    Buffer {
        sample_rate: 44100,
        samples,
    }
}
