//! The Footsteppr physical modeling footstep synthesis engine — a port of <https://github.com/increpare/bfxr2>

#![allow(clippy::module_name_repetitions)]

mod dsp;
mod envelope;
mod render;
mod sound;
mod terrains;

pub use render::{render, render_at_sample_rate};
pub use sound::{FootstepSound, Terrain};

/// Render a footstep sound for `terrain` using `seed`.
#[must_use]
pub fn render_terrain(terrain: Terrain, seed: u32) -> crate::core::Buffer {
    let sound = FootstepSound {
        terrain,
        ..FootstepSound::default()
    };
    let mut rng = crate::core::Prng::new(seed);
    render(&sound, &mut rng)
}
