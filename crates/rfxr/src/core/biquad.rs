//! Reference: <https://www.w3.org/TR/webaudio/#filters-characteristics>
//! For lowpass and highpass, `Q` is interpreted in decibels, as Web Audio
//! specifies. For allpass it is linear.

#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::module_name_repetitions
)]

/// Filter response type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BiquadKind {
    /// Attenuates above the cutoff.
    LowPass,
    /// Attenuates below the cutoff.
    HighPass,
    /// Flat magnitude, frequency-dependent phase shift.
    AllPass,
}

/// A direct-form-1 biquad.
#[derive(Clone, Debug)]
pub struct Biquad {
    kind: BiquadKind,
    sample_rate: f64,
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
}

impl Biquad {
    /// Create a filter with a flat pass-through response until `set` is called.
    #[must_use]
    pub fn new(kind: BiquadKind, sample_rate: f64) -> Self {
        Self {
            kind,
            sample_rate,
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
        }
    }

    /// Recompute coefficients for a cutoff and Q.
    pub fn set(&mut self, frequency: f64, q: f64) {
        let nyquist = self.sample_rate * 0.5;
        // Web Audio normalises frequency against Nyquist and clamps to [0, 1].
        let normalised = (frequency / nyquist).clamp(0.0, 1.0);

        match self.kind {
            BiquadKind::LowPass => self.set_low_pass(normalised, q),
            BiquadKind::HighPass => self.set_high_pass(normalised, q),
            BiquadKind::AllPass => self.set_all_pass(normalised, q),
        }
    }

    fn set_low_pass(&mut self, normalised: f64, q_db: f64) {
        if normalised >= 1.0 {
            // Fully open: pass through.
            self.set_coefficients(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
            return;
        }
        if normalised <= 0.0 {
            // Fully closed: silence.
            self.set_coefficients(0.0, 0.0, 0.0, 1.0, 0.0, 0.0);
            return;
        }
        let q = linear_from_db(q_db);
        let w0 = core::f64::consts::PI * normalised;
        let alpha = libm::sin(w0) / (2.0 * q);
        let cos_w0 = libm::cos(w0);

        let b0 = (1.0 - cos_w0) * 0.5;
        let b1 = 1.0 - cos_w0;
        let b2 = (1.0 - cos_w0) * 0.5;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha;
        self.set_coefficients(b0, b1, b2, a0, a1, a2);
    }

    fn set_high_pass(&mut self, normalised: f64, q_db: f64) {
        if normalised >= 1.0 {
            self.set_coefficients(0.0, 0.0, 0.0, 1.0, 0.0, 0.0);
            return;
        }
        if normalised <= 0.0 {
            self.set_coefficients(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
            return;
        }
        let q = linear_from_db(q_db);
        let w0 = core::f64::consts::PI * normalised;
        let alpha = libm::sin(w0) / (2.0 * q);
        let cos_w0 = libm::cos(w0);

        let b0 = (1.0 + cos_w0) * 0.5;
        let b1 = -(1.0 + cos_w0);
        let b2 = (1.0 + cos_w0) * 0.5;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha;
        self.set_coefficients(b0, b1, b2, a0, a1, a2);
    }

    fn set_all_pass(&mut self, normalised: f64, q: f64) {
        let normalised = normalised.clamp(f64::MIN_POSITIVE, 1.0 - f64::EPSILON);
        let q = if q <= 0.0 { f64::MIN_POSITIVE } else { q };
        let w0 = core::f64::consts::PI * normalised;
        let alpha = libm::sin(w0) / (2.0 * q);
        let cos_w0 = libm::cos(w0);

        let b0 = 1.0 - alpha;
        let b1 = -2.0 * cos_w0;
        let b2 = 1.0 + alpha;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha;
        self.set_coefficients(b0, b1, b2, a0, a1, a2);
    }

    fn set_coefficients(&mut self, b0: f64, b1: f64, b2: f64, a0: f64, a1: f64, a2: f64) {
        let inv_a0 = if libm::fabs(a0) < f64::MIN_POSITIVE {
            0.0
        } else {
            1.0 / a0
        };
        self.b0 = b0 * inv_a0;
        self.b1 = b1 * inv_a0;
        self.b2 = b2 * inv_a0;
        self.a1 = a1 * inv_a0;
        self.a2 = a2 * inv_a0;
    }

    /// Process one sample.
    pub fn process(&mut self, input: f64) -> f64 {
        let out = self.b0 * input + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = input;
        self.y2 = self.y1;
        self.y1 = out;
        out
    }

    /// Clear filter memory.
    pub fn reset(&mut self) {
        self.x1 = 0.0;
        self.x2 = 0.0;
        self.y1 = 0.0;
        self.y2 = 0.0;
    }
}

/// Web Audio expresses lowpass/highpass Q in decibels.
fn linear_from_db(db: f64) -> f64 {
    let q = libm::pow(10.0, db / 20.0);
    if q < f64::MIN_POSITIVE {
        f64::MIN_POSITIVE
    } else {
        q
    }
}

#[cfg(test)]
mod tests {
    use super::{Biquad, BiquadKind};

    /// Feed a sine at `freq` and report the steady-state RMS gain.
    fn gain_at(kind: BiquadKind, cutoff: f64, q: f64, freq: f64) -> f64 {
        let sr = 44100.0;
        let mut f = Biquad::new(kind, sr);
        f.set(cutoff, q);
        let n = 44100;
        let mut sum_sq = 0.0;
        for i in 0..n {
            let t = i as f64 / sr;
            let x = libm::sin(2.0 * core::f64::consts::PI * freq * t);
            let y = f.process(x);
            // Skip the transient.
            if i > n / 2 {
                sum_sq += y * y;
            }
        }
        libm::sqrt(sum_sq / (n / 2) as f64) * libm::sqrt(2.0)
    }

    #[test]
    fn lowpass_passes_below_and_stops_above_cutoff() {
        let pass = gain_at(BiquadKind::LowPass, 1000.0, 0.0, 100.0);
        let stop = gain_at(BiquadKind::LowPass, 1000.0, 0.0, 8000.0);
        assert!(pass > 0.9, "passband gain {pass} should be near 1");
        assert!(stop < 0.1, "stopband gain {stop} should be near 0");
    }

    #[test]
    fn highpass_stops_below_and_passes_above_cutoff() {
        let stop = gain_at(BiquadKind::HighPass, 1000.0, 0.0, 100.0);
        let pass = gain_at(BiquadKind::HighPass, 1000.0, 0.0, 8000.0);
        assert!(stop < 0.1, "stopband gain {stop} should be near 0");
        assert!(pass > 0.9, "passband gain {pass} should be near 1");
    }

    #[test]
    fn allpass_preserves_magnitude_everywhere() {
        for freq in [100.0, 500.0, 2000.0, 8000.0] {
            let g = gain_at(BiquadKind::AllPass, 1000.0, 1.0, freq);
            assert!((g - 1.0).abs() < 0.05, "allpass gain at {freq} Hz was {g}");
        }
    }

    #[test]
    fn reset_clears_filter_memory() {
        let mut f = Biquad::new(BiquadKind::LowPass, 44100.0);
        f.set(1000.0, 0.0);
        for _ in 0..100 {
            f.process(1.0);
        }
        f.reset();
        let first = f.process(0.0);
        assert!(first.abs() < 1e-12, "state survived reset: {first}");
    }

    #[test]
    fn nyquist_and_zero_cutoffs_do_not_produce_nan() {
        for cutoff in [0.0, 22050.0, 44100.0] {
            let mut f = Biquad::new(BiquadKind::LowPass, 44100.0);
            f.set(cutoff, 0.0);
            let y = f.process(1.0);
            assert!(y.is_finite(), "cutoff {cutoff} produced {y}");
        }
    }
}
