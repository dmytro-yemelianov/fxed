//! Delay line primitive for flanger and chorus effects.

#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

use alloc::vec;
use alloc::vec::Vec;

/// A circular delay buffer of fixed capacity with fractional interpolation.
#[derive(Clone, Debug)]
pub struct Delay {
    buffer: Vec<f32>,
    pos: usize,
}

impl Delay {
    /// Create a delay line with specified sample capacity.
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        Self {
            buffer: vec![0.0; capacity],
            pos: 0,
        }
    }

    /// Push a sample into the delay line.
    pub fn push(&mut self, sample: f32) {
        if self.buffer.is_empty() {
            return;
        }
        self.buffer[self.pos] = sample;
        self.pos = (self.pos + 1) % self.buffer.len();
    }

    /// Read a sample `offset` steps in the past with linear interpolation.
    #[must_use]
    pub fn read_fractional(&self, offset: f64) -> f32 {
        if self.buffer.is_empty() {
            return 0.0;
        }
        let cap = self.buffer.len();
        let clamped = offset.clamp(0.0, (cap - 1) as f64);
        let i = clamped as usize;
        let frac = (clamped - (i as f64)) as f32;

        let idx0 = (self.pos + cap - i - 1) % cap;
        let idx1 = (self.pos + cap - i - 2) % cap;

        let s0 = self.buffer[idx0];
        let s1 = self.buffer[idx1];
        s0 + (s1 - s0) * frac
    }

    /// Reset the delay line to silence.
    pub fn reset(&mut self) {
        self.buffer.fill(0.0);
        self.pos = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::Delay;

    #[test]
    fn delay_line_stores_and_retrieves_samples() {
        let mut d = Delay::new(10);
        d.push(1.0);
        d.push(0.5);
        assert!((d.read_fractional(0.0) - 0.5).abs() < 1e-6);
        assert!((d.read_fractional(1.0) - 1.0).abs() < 1e-6);
    }
}
