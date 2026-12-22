//! Offline rendering of pfxr's node graph.
//!
//! Signal path, transcribed from `playSound.ts` at commit 7f7abbc:
//!
//! ```text
//! vibrato LFO ──▶ oscillator.frequency
//! oscillator ──▶ noise ──▶ phaser ──▶ lowPass ──▶ highPass ──┐
//!                                                             ├─▶ envelope ──▶ gain
//! tremolo LFO ────────────────────────────────────────────────┘
//! ```
//!
//! Two faithfulness notes. The chain runs lowPass *then* highPass, matching the
//! source rather than the node names. And the tremolo LFO is summed into the
//! envelope's audio input rather than modulating its gain — that is what the
//! original does, and it changes the sound.

use crate::core::{Automation, Biquad, BiquadKind, Buffer, Prng};
use crate::pfxr::noise::NoiseShaper;
use crate::pfxr::oscillator::{Oscillator, WaveForm};
use crate::pfxr::sound::Sound;
use crate::pfxr::templates::{sound_from_template, Template};

/// pfxr clamps the swept oscillator frequency to the `frequency` field's max.
const MAX_FREQUENCY: f64 = 4000.0;

/// Render into a caller-provided slice, returning the number of samples written.
///
/// Truncation is silent and deliberate: when `out` is shorter than the sound it is
/// filled and `out.len()` returned. Embedded callers render into a fixed voice
/// buffer and already cap length, so a short slice is the normal case, not an error.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::module_name_repetitions
)]
pub fn render_into(sound: &Sound, sample_rate: u32, rng: &mut Prng, out: &mut [f32]) -> usize {
    let sr = f64::from(sample_rate);
    let duration = sound.duration();
    let len = (duration * sr) as usize;
    let n = len.min(out.len());
    if len == 0 {
        return 0;
    }

    // Oscillator pitch envelope, mirroring createOscillator.
    let pitch_delay_time = duration * sound.pitch_delay;
    let pitch_duration_time = (duration - pitch_delay_time) * sound.pitch_duration;
    let target = (sound.frequency + sound.pitch_delta).clamp(0.0, MAX_FREQUENCY);

    let mut pitch = Automation::new(sound.frequency);
    pitch.set_value_at_time(sound.frequency, 0.0);
    pitch.linear_ramp_to_value_at_time(sound.frequency, pitch_delay_time);
    pitch.linear_ramp_to_value_at_time(target, pitch_delay_time + pitch_duration_time);

    // Amplitude envelope, mirroring createEnveloppe. The setValueAtTime at
    // `attack` deliberately collides with the ramp arriving at the same
    // instant, producing the punch discontinuity.
    let attack = sound.attack_time;
    let sustain_end = attack + sound.sustain_time;
    let decay_end = sustain_end + sound.decay_time;
    let punched = 1.0 - sound.sustain_punch;

    let mut amp = Automation::new(0.0);
    amp.set_value_at_time(0.0, 0.0);
    amp.linear_ramp_to_value_at_time(punched, attack);
    amp.set_value_at_time(1.0, attack);
    amp.linear_ramp_to_value_at_time(punched, sustain_end);
    amp.linear_ramp_to_value_at_time(0.0, decay_end);

    let mut osc = Oscillator::new(WaveForm::from_index(sound.wave_form), sr);
    let mut vibrato = Oscillator::new(WaveForm::Sine, sr);
    let mut tremolo = Oscillator::new(WaveForm::Sine, sr);
    let mut phaser_lfo = Oscillator::new(WaveForm::Sine, sr);

    let shaper = NoiseShaper::new(sound.noise_amount, rng);

    let mut low_pass = Biquad::new(BiquadKind::LowPass, sr);
    low_pass.set(sound.low_pass_cutoff, sound.low_pass_resonance);
    let mut high_pass = Biquad::new(BiquadKind::HighPass, sr);
    high_pass.set(sound.high_pass_cutoff, sound.high_pass_resonance);
    let mut phaser = Biquad::new(BiquadKind::AllPass, sr);

    for (i, slot) in out.iter_mut().take(n).enumerate() {
        let t = i as f64 / sr;

        // Vibrato LFO modulates oscillator frequency additively.
        let vib = vibrato.process(sound.vibrato_rate) * sound.vibrato_depth;
        let frequency = pitch.value_at(t) + vib;

        let mut signal = osc.process(frequency);

        // Waveshaper.
        signal = shaper.process(signal);

        // Phaser: an all-pass whose centre frequency is swept by its own LFO.
        let sweep = phaser_lfo.process(sound.phaser_lfo_frequency) * sound.phaser_depth;
        phaser.set(sound.phaser_base_frequency + sweep, 1.0);
        signal = phaser.process(signal);

        // Filters, in source order.
        signal = low_pass.process(signal);
        signal = high_pass.process(signal);

        // Tremolo is summed into the envelope's input, not multiplied.
        signal += tremolo.process(sound.tremolo_rate) * sound.tremolo_depth;

        // Envelope, then master gain.
        signal *= amp.value_at(t);
        signal *= sound.volume;

        *slot = signal as f32;
    }

    n
}

/// Render a sound, allocating a `Buffer` for the result.
#[must_use]
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::module_name_repetitions
)]
pub fn render(sound: &Sound, sample_rate: u32, rng: &mut Prng) -> Buffer {
    let len = (sound.duration() * f64::from(sample_rate)) as usize;
    let mut buffer = Buffer::new(sample_rate, len);
    let written = render_into(sound, sample_rate, rng, &mut buffer.samples);
    debug_assert_eq!(written, len);
    buffer
}

/// Render a named template at a seed.
#[must_use]
#[allow(clippy::module_name_repetitions)]
pub fn render_template(template: Template, seed: u32, sample_rate: u32) -> Buffer {
    let sound = sound_from_template(template, seed);
    // A *fresh* stream, not a continuation. pfxr generates parameters from its
    // own `Random` instance and draws noise from the global `Math.random`, so
    // the two streams are independent. The oracle dumper reinstalls the shim
    // before rendering to match this exactly — see Task 13.
    let mut rng = Prng::new(seed);
    render(&sound, sample_rate, &mut rng)
}

#[cfg(test)]
mod tests {
    use super::{render, render_template};
    use crate::core::Prng;
    use crate::pfxr::{Sound, Template};

    #[test]
    fn output_length_matches_duration() {
        let mut s = Sound::default();
        s.attack_time = 0.1;
        s.sustain_time = 0.2;
        s.decay_time = 0.2;
        let mut rng = Prng::new(1);
        let buf = render(&s, 44100, &mut rng);
        assert_eq!(buf.samples.len(), (0.5 * 44100.0) as usize);
        assert_eq!(buf.sample_rate, 44100);
    }

    #[test]
    fn every_template_produces_audible_finite_output() {
        for template in Template::ALL {
            let buf = render_template(template, 4242, 44100);
            assert!(
                !buf.samples.is_empty(),
                "{} produced nothing",
                template.name()
            );
            assert!(
                buf.samples.iter().all(|s| s.is_finite()),
                "{} produced non-finite samples",
                template.name()
            );
            assert!(
                buf.peak() > 1e-4,
                "{} was silent (peak {})",
                template.name(),
                buf.peak()
            );
            assert!(
                buf.peak() <= 20.0,
                "{} blew up (peak {})",
                template.name(),
                buf.peak()
            );
        }
    }

    #[test]
    fn envelope_starts_and_ends_near_silence() {
        let buf = render_template(Template::Pickup, 7, 44100);
        assert!(buf.samples[0].abs() < 1e-3, "attack did not start at zero");
        let last = buf.samples[buf.samples.len() - 1];
        assert!(last.abs() < 1e-2, "decay did not reach zero, got {last}");
    }

    #[test]
    fn zero_duration_sound_returns_an_empty_buffer() {
        let mut s = Sound::default();
        s.attack_time = 0.0;
        s.sustain_time = 0.0;
        s.decay_time = 0.0;
        let mut rng = Prng::new(1);
        let buf = render(&s, 44100, &mut rng);
        assert!(buf.samples.is_empty());
    }
}
