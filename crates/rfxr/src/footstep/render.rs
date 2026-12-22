//! Footsteppr synthesis render loop.

#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

use alloc::vec::Vec;

use crate::core::{Buffer, Prng};
use crate::footstep::envelope::generate_step_envelope;
use crate::footstep::sound::FootstepSound;
use crate::footstep::terrains::generate_terrain_texture;

/// Render a footstep sound using `sound` parameters and `rng` at `sample_rate`.
#[must_use]
pub fn render_at_sample_rate(sound: &FootstepSound, rng: &mut Prng, sample_rate: u32) -> Buffer {
    let envelope_signal = generate_step_envelope(sound, sample_rate);
    let sample_rate_f32 = sample_rate as f32;

    let terrain_signal =
        generate_terrain_texture(sound.terrain, &envelope_signal, rng, sample_rate_f32);

    let vol = sound.master_volume as f32;
    let mut samples = Vec::with_capacity(terrain_signal.len());

    for &sample in &terrain_signal {
        let s = sample * vol;
        let clamped = s.clamp(-1.0, 1.0);
        let boosted = clamped * 4.0;
        samples.push(boosted.clamp(-1.0, 1.0));
    }

    Buffer {
        samples,
        sample_rate,
    }
}

/// Render a footstep sound at standard 44,100 Hz.
#[must_use]
pub fn render(sound: &FootstepSound, rng: &mut Prng) -> Buffer {
    render_at_sample_rate(sound, rng, 44100)
}
