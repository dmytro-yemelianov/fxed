//! Mono sample buffer.

use alloc::vec;
use alloc::vec::Vec;

/// A mono buffer of `f32` samples at a known sample rate.
#[derive(Clone, Debug)]
pub struct Buffer {
    /// Sample data, nominally in `[-1.0, 1.0]`.
    pub samples: Vec<f32>,
    /// Samples per second.
    pub sample_rate: u32,
}

impl Buffer {
    /// Allocate `len` silent samples.
    #[must_use]
    pub fn new(sample_rate: u32, len: usize) -> Self {
        Self {
            samples: vec![0.0; len],
            sample_rate,
        }
    }

    /// Largest absolute sample value.
    #[must_use]
    pub fn peak(&self) -> f32 {
        self.samples
            .iter()
            .fold(0.0_f32, |acc, s| acc.max(libm::fabsf(*s)))
    }

    /// Scale so the peak equals `target_peak`. Silence is left untouched.
    pub fn normalize(&mut self, target_peak: f32) {
        let peak = self.peak();
        if peak <= f32::EPSILON {
            return;
        }
        let gain = target_peak / peak;
        for s in &mut self.samples {
            *s *= gain;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Buffer;

    #[test]
    fn peak_reports_the_largest_absolute_sample() {
        let mut b = Buffer::new(44100, 4);
        b.samples = alloc::vec![0.1, -0.7, 0.3, 0.2];
        assert!((b.peak() - 0.7).abs() < 1e-6);
    }

    #[test]
    fn normalize_scales_the_peak_to_the_target() {
        let mut b = Buffer::new(44100, 3);
        b.samples = alloc::vec![0.1, -0.2, 0.05];
        b.normalize(1.0);
        assert!((b.peak() - 1.0).abs() < 1e-6);
        // Relative shape is preserved.
        assert!((b.samples[0] / b.samples[1] + 0.5).abs() < 1e-6);
    }

    #[test]
    fn normalize_leaves_silence_untouched() {
        let mut b = Buffer::new(44100, 3);
        b.samples = alloc::vec![0.0, 0.0, 0.0];
        b.normalize(1.0);
        assert!(
            b.samples.iter().all(|s| *s == 0.0),
            "silence must not divide by zero"
        );
    }
}
