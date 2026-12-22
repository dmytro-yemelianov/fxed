//! Heel-roll-ball step envelope generators for Footsteppr.

#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

use crate::footstep::sound::FootstepSound;

/// Core `step(n)` curve function.
///
/// Computes `((x^3 * n) - (x * n)) * (1 - x) * (-1.5)` for `x` in `(0, 1)`.
#[must_use]
pub fn step_curve(n: f64, x: f64) -> f64 {
    if x <= 0.0 || x >= 1.0 {
        0.0
    } else {
        let x2 = x * x;
        let x3 = x2 * x;
        ((x3 * n) - (x * n)) * (1.0 - x) * (-1.5)
    }
}

/// Compute the combined step envelope value at normalized position `y` in `[0, 1]`.
#[must_use]
pub fn step_envelope_normalized(heel: f64, roll: f64, ball: f64, y: f64) -> f64 {
    if y <= 0.0 || y >= 1.0 {
        return 0.0;
    }

    let heel_x = y / 0.3333;
    let roll_x = (y - 0.125) / (0.875 - 0.125);
    let ball_x = (y - 0.6667) / (1.0 - 0.6667);

    let heel_val = step_curve(heel, heel_x);
    let roll_val = step_curve(roll, roll_x);
    let ball_val = step_curve(ball, ball_x);

    heel_val + roll_val + ball_val
}

/// Generate a full step envelope signal buffer for `sound` at `sample_rate`.
#[must_use]
pub fn generate_step_envelope(sound: &FootstepSound, sample_rate: u32) -> alloc::vec::Vec<f32> {
    let step_length = sound.step_length_seconds();
    let num_samples = (step_length * f64::from(sample_rate)) as usize;
    let mut signal = alloc::vec::Vec::with_capacity(num_samples);

    for i in 0..num_samples {
        let t = (i as f64) / f64::from(sample_rate);
        let y = t / step_length;
        let env_val = step_envelope_normalized(sound.heel, sound.roll, sound.ball, y);
        signal.push(env_val as f32);
    }

    signal
}
