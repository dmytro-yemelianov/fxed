use rfxr::bfxr::{render_generator, Generator};
use rfxr::footstep::{render_terrain, Terrain};
use rfxr::pfxr::{render_template, Template};

#[test]
fn identical_seeds_produce_identical_bytes() {
    for template in Template::ALL {
        let a = render_template(template, 31337, 44100).to_wav();
        let b = render_template(template, 31337, 44100).to_wav();
        assert_eq!(a, b, "pfxr {} was not reproducible", template.name());
    }

    for generator in Generator::ALL {
        let a = render_generator(generator, 31337).to_wav();
        let b = render_generator(generator, 31337).to_wav();
        assert_eq!(a, b, "bfxr {} was not reproducible", generator.name());
    }

    for terrain in Terrain::ALL {
        let a = render_terrain(terrain, 31337).to_wav();
        let b = render_terrain(terrain, 31337).to_wav();
        assert_eq!(a, b, "footstep {} was not reproducible", terrain.name());
    }
}

#[test]
fn different_seeds_produce_different_audio() {
    // DEFAULT ignores the seed, so it is excluded.
    for template in Template::ALL
        .into_iter()
        .filter(|t| *t != Template::Default)
    {
        let a = render_template(template, 1, 44100).to_wav();
        let b = render_template(template, 2, 44100).to_wav();
        assert_ne!(a, b, "pfxr {} ignored its seed", template.name());
    }

    for generator in Generator::ALL {
        let a = render_generator(generator, 1).to_wav();
        let b = render_generator(generator, 2).to_wav();
        assert_ne!(a, b, "bfxr {} ignored its seed", generator.name());
    }

    for terrain in Terrain::ALL {
        let a = render_terrain(terrain, 1).to_wav();
        let b = render_terrain(terrain, 2).to_wav();
        assert_ne!(a, b, "footstep {} ignored its seed", terrain.name());
    }
}
