//! Seeded pseudo-random number generation.
//!
//! A port of pfxr's `Random` class (xorshift128). Bit-exact with the original,
//! including its signed-to-unsigned conversion and its division by `2^32 - 1`.

#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

/// Deterministic xorshift128 generator matching pfxr's `Random`.
#[derive(Clone, Debug)]
pub struct Prng {
    x: u32,
    y: u32,
    z: u32,
    w: u32,
}

impl Prng {
    /// Seed the generator and discard 32 draws, exactly as pfxr does.
    #[must_use]
    pub fn new(seed: u32) -> Self {
        let mut p = Self {
            x: seed,
            y: 362_436_069,
            z: 521_288_629,
            w: 88_675_123,
        };
        for _ in 0..32 {
            p.next_u32();
        }
        p
    }

    /// Draw the next 32-bit value.
    ///
    /// JavaScript bitwise operators produce signed 32-bit integers, so pfxr
    /// adds `0x8000_0000` to reach unsigned range. In Rust the arithmetic is
    /// already unsigned, so that addition is reproduced with a wrapping add.
    pub fn next_u32(&mut self) -> u32 {
        let t = self.x ^ (self.x << 11);
        self.x = self.y;
        self.y = self.z;
        self.z = self.w;
        self.w = self.w ^ (self.w >> 19) ^ (t ^ (t >> 8));
        self.w.wrapping_add(0x8000_0000)
    }

    /// Draw a float in `[min, max]`, inclusive of both ends.
    ///
    /// Divides by `2^32 - 1` — not `2^32` — matching pfxr's `Random.number`.
    /// Use this for parameter generation.
    pub fn number(&mut self, min: f64, max: f64) -> f64 {
        let u = f64::from(self.next_u32());
        min + (max - min) * u / 4_294_967_295.0
    }

    /// Draw a float in `[0, 1)`, matching JavaScript's `Math.random` contract.
    ///
    /// Divides by `2^32`, so `1.0` is unreachable. Use this anywhere the
    /// reference engines call `Math.random` — notably the noise curves.
    pub fn next_unit_f64(&mut self) -> f64 {
        f64::from(self.next_u32()) / 4_294_967_296.0
    }

    /// Draw `true` with the given probability.
    pub fn boolean(&mut self, true_probability: f64) -> bool {
        self.number(0.0, 1.0) < true_probability
    }

    /// Pick an element uniformly.
    ///
    /// # Panics
    /// Panics if `values` is empty.
    pub fn from_slice<T: Copy>(&mut self, values: &[T]) -> T {
        assert!(!values.is_empty(), "from_slice requires a non-empty slice");
        let idx = libm::floor(self.number(0.0, values.len() as f64)) as usize;
        values[idx.min(values.len() - 1)]
    }
}

#[cfg(test)]
mod tests {
    use super::Prng;

    // Captured from pfxr's Random class at commit 7f7abbc, seed 42.
    const PFXR_SEED_42: [u32; 3] = [3702322573, 1575993709, 891087105];

    #[test]
    fn matches_pfxr_first_draws_for_seed_42() {
        let mut rng = Prng::new(42);
        for (i, want) in PFXR_SEED_42.iter().enumerate() {
            assert_eq!(rng.next_u32(), *want, "draw {i}");
        }
    }

    #[test]
    fn number_spans_the_requested_range() {
        let mut rng = Prng::new(7);
        for _ in 0..1000 {
            let v = rng.number(10.0, 20.0);
            assert!((10.0..=20.0).contains(&v), "out of range: {v}");
        }
    }

    #[test]
    fn next_unit_f64_never_reaches_one() {
        let mut rng = Prng::new(11);
        for _ in 0..10_000 {
            let v = rng.next_unit_f64();
            assert!((0.0..1.0).contains(&v), "Math.random contract broken: {v}");
        }
    }

    #[test]
    fn from_slice_never_indexes_out_of_bounds() {
        let mut rng = Prng::new(3);
        let opts = [0i32, 1, 2, 3];
        for _ in 0..1000 {
            let v = rng.from_slice(&opts);
            assert!(opts.contains(&v));
        }
    }
}
