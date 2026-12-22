//! pfxr's WaveShaper-based noise.
//!
//! pfxr fills a 44100-entry transfer curve using `Math.random()`:
//!
//! ```text
//! x = (i * 2) / n - 1
//! curve[i] = ((3 + random() * amount) * x * 20 * DEG)
//!            / (PI + random() * amount * abs(x))
//! ```
//!
//! rfxr draws from a seeded [`Prng`] instead, so the curve is reproducible.

#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::module_name_repetitions
)]

use alloc::vec::Vec;

use crate::core::Prng;

/// Curve length, matching pfxr's `n_samples`.
const CURVE_LEN: usize = 44_100;
/// pfxr's `deg` constant.
const DEG: f64 = core::f64::consts::PI / 180.0;

/// Storage type for curve entries. RNG draws and the numerator/denominator
/// arithmetic always happen in `f64`; only the value stored per entry narrows
/// under `embedded`, halving the curve's footprint from 352,800 B to
/// 176,400 B. `process` widens back to `f64` for interpolation, so only the
/// stored endpoints lose precision, not the interpolation arithmetic.
#[cfg(not(feature = "embedded"))]
type CurveSample = f64;
#[cfg(feature = "embedded")]
type CurveSample = f32;

/// Widen a stored curve entry back to `f64` for interpolation. A plain
/// identity under the default build (where `CurveSample` is already `f64`)
/// and a true widening conversion under `embedded`.
#[cfg(not(feature = "embedded"))]
fn widen(x: CurveSample) -> f64 {
    x
}
#[cfg(feature = "embedded")]
fn widen(x: CurveSample) -> f64 {
    f64::from(x)
}

/// A waveshaper transfer curve.
#[derive(Clone, Debug)]
pub struct NoiseShaper {
    curve: Vec<CurveSample>,
}

impl NoiseShaper {
    /// Build the curve, drawing `2 * CURVE_LEN` values from `rng` in pfxr's
    /// order: the numerator draw precedes the denominator draw for each entry.
    #[must_use]
    pub fn new(noise_amount: f64, rng: &mut Prng) -> Self {
        let mut curve = Vec::with_capacity(CURVE_LEN);
        for i in 0..CURVE_LEN {
            let x = (i as f64 * 2.0) / CURVE_LEN as f64 - 1.0;
            // `next_unit_f64`, not `number(0, 1)`: these stand in for
            // `Math.random()`, which the oracle shim divides by 2^32.
            let r1 = rng.next_unit_f64();
            let r2 = rng.next_unit_f64();
            let numerator = (3.0 + r1 * noise_amount) * x * 20.0 * DEG;
            let denominator = core::f64::consts::PI + r2 * noise_amount * libm::fabs(x);
            curve.push((numerator / denominator) as CurveSample);
        }
        Self { curve }
    }

    /// Apply the transfer curve with linear interpolation.
    ///
    /// Web Audio maps input `[-1, 1]` across the curve and clamps beyond it.
    #[must_use]
    pub fn process(&self, input: f64) -> f64 {
        let clamped = input.clamp(-1.0, 1.0);
        let pos = (clamped + 1.0) * 0.5 * (CURVE_LEN - 1) as f64;
        let i = pos as usize;
        let j = (i + 1).min(CURVE_LEN - 1);
        let frac = pos - libm::floor(pos);
        let a = widen(self.curve[i]);
        let b = widen(self.curve[j]);
        a + (b - a) * frac
    }
}

#[cfg(test)]
mod tests {
    use super::NoiseShaper;
    use crate::core::Prng;

    #[test]
    fn zero_amount_is_near_identity_in_shape() {
        let mut rng = Prng::new(1);
        let shaper = NoiseShaper::new(0.0, &mut rng);
        // With no noise the curve is a fixed odd-symmetric function; it must
        // at minimum preserve sign and monotonicity.
        let a = shaper.process(-0.5);
        let b = shaper.process(0.0);
        let c = shaper.process(0.5);
        assert!(a < b && b < c, "curve is not monotonic: {a} {b} {c}");
        assert!(b.abs() < 1e-4, "midpoint should be near zero, got {b}");
    }

    #[test]
    fn same_seed_produces_the_same_curve() {
        let mut r1 = Prng::new(99);
        let mut r2 = Prng::new(99);
        let a = NoiseShaper::new(300.0, &mut r1);
        let b = NoiseShaper::new(300.0, &mut r2);
        for x in [-1.0, -0.3, 0.0, 0.3, 1.0] {
            assert!(
                (a.process(x) - b.process(x)).abs() < 1e-12,
                "diverged at {x}"
            );
        }
    }

    #[test]
    fn different_seeds_produce_different_curves() {
        let mut r1 = Prng::new(1);
        let mut r2 = Prng::new(2);
        let a = NoiseShaper::new(400.0, &mut r1);
        let b = NoiseShaper::new(400.0, &mut r2);
        let diff: f64 = [-0.8, -0.2, 0.2, 0.8]
            .iter()
            .map(|x| (a.process(*x) - b.process(*x)).abs())
            .sum();
        assert!(diff > 1e-9, "curves were identical across seeds");
    }

    #[test]
    fn out_of_range_input_is_clamped_not_panicking() {
        let mut rng = Prng::new(5);
        let shaper = NoiseShaper::new(100.0, &mut rng);
        assert!(shaper.process(-5.0).is_finite());
        assert!(shaper.process(5.0).is_finite());
    }
}
