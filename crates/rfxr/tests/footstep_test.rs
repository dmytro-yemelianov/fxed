//! Integration tests for the Footsteppr synthesis engine.

use rfxr::core::Prng;
use rfxr::footstep::{render_terrain, FootstepSound, Terrain};

#[test]
fn default_footstep_sound_renders_audio() {
    let sound = FootstepSound::default();
    let mut rng = Prng::new(42);
    let buffer = rfxr::footstep::render(&sound, &mut rng);
    assert_eq!(buffer.sample_rate, 44100);
    assert!(!buffer.samples.is_empty());
    assert!(buffer.peak() > 0.0);
}

#[test]
fn every_terrain_renders_valid_audio() {
    for terrain in Terrain::ALL {
        for seed in [1, 42, 1337] {
            let buffer = render_terrain(terrain, seed);
            assert!(
                !buffer.samples.is_empty(),
                "{} seed {}: empty buffer",
                terrain.name(),
                seed
            );
            assert!(
                buffer.peak() > 0.0,
                "{} seed {}: silent buffer",
                terrain.name(),
                seed
            );
            for &s in &buffer.samples {
                assert!(
                    s.is_finite(),
                    "{} seed {}: non-finite sample",
                    terrain.name(),
                    seed
                );
                assert!(
                    s >= -1.0 && s <= 1.0,
                    "{} seed {}: sample out of range",
                    terrain.name(),
                    seed
                );
            }
        }
    }
}
