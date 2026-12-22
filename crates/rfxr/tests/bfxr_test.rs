//! Integration tests for the bfxr synthesis engine.

use rfxr::bfxr::{render_generator, BfxrSound, Generator};
use rfxr::core::Prng;

#[test]
fn default_bfxr_sound_renders_audio() {
    let sound = BfxrSound::default();
    let mut rng = Prng::new(42);
    let buffer = rfxr::bfxr::render(&sound, &mut rng);
    assert_eq!(buffer.sample_rate, 44100);
    assert!(!buffer.samples.is_empty());
    assert!(buffer.peak() > 0.0);
}

#[test]
fn every_bfxr_generator_renders_valid_audio() {
    for generator in Generator::ALL {
        for seed in [1, 42, 1337] {
            let buffer = render_generator(generator, seed);
            assert!(
                !buffer.samples.is_empty(),
                "{} seed {}: empty buffer",
                generator.name(),
                seed
            );
            assert!(
                buffer.peak() > 0.0,
                "{} seed {}: silent buffer",
                generator.name(),
                seed
            );
            for &s in &buffer.samples {
                assert!(
                    s.is_finite(),
                    "{} seed {}: non-finite sample",
                    generator.name(),
                    seed
                );
                assert!(
                    s >= -1.0 && s <= 1.0,
                    "{} seed {}: sample out of range",
                    generator.name(),
                    seed
                );
            }
        }
    }
}
