//! The bfxr engine — a port of <https://github.com/increpare/bfxr2>

#![allow(clippy::module_name_repetitions)]

mod generators;
mod render;
mod sound;
mod waves;

pub use generators::{sound_from_generator, Generator};
pub use render::render;
pub use sound::BfxrSound;
pub use waves::{BfxrWave, AKWF_FMSYNTH, AKWF_ORGAN, AKWF_VOICE};

/// Render a bfxr sound from a generator and seed.
#[must_use]
pub fn render_generator(generator: Generator, seed: u32) -> crate::core::Buffer {
    let sound = sound_from_generator(generator, seed);
    let mut rng = crate::core::Prng::new(seed);
    render(&sound, &mut rng)
}
