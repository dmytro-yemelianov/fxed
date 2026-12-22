//! Genome and mutation tests. Deliberately its own test binary: `tests/heap.rs`
//! installs a tracking global allocator and must keep exactly one `#[test]`.
#![cfg(feature = "pfxr")]

use rfxr::pfxr::{FieldKind, Locus, Sound, GENES};

/// The genome and the field table are two parallel arrays indexed by the same
/// number. If they ever disagree on order, every mutation silently applies the
/// wrong bounds to the wrong parameter.
#[test]
fn genome_matches_the_field_table() {
    assert_eq!(GENES.len(), Sound::FIELDS.len());

    for (index, (gene, field)) in GENES.iter().zip(Sound::FIELDS.iter()).enumerate() {
        assert_eq!(
            gene.name, field.name,
            "index {index}: gene {:?} vs field {:?}",
            gene.name, field.name
        );

        // A Radio field is a discrete choice and must be a Choice locus; a Range
        // field is continuous and must not be.
        match (field.kind, gene.locus) {
            (FieldKind::Radio, Locus::Choice { count }) => {
                let expected = (field.max - field.min) as u8 + 1;
                assert_eq!(
                    count, expected,
                    "{}: Choice count {count} does not span {}..{}",
                    field.name, field.min, field.max
                );
            }
            (FieldKind::Range, Locus::Choice { .. }) => {
                panic!("{}: continuous field given a Choice locus", field.name);
            }
            (FieldKind::Radio, other) => {
                panic!("{}: discrete field given {other:?}", field.name);
            }
            (FieldKind::Range, _) => {}
        }
    }
}

/// A zero or negative sigma would freeze a gene; a floor of zero would make
/// `log(x + floor)` undefined at the bottom of a gene's own domain.
#[test]
fn every_locus_is_usable() {
    for gene in &GENES {
        match gene.locus {
            Locus::Linear { sigma } => {
                assert!(sigma > 0.0, "{}: sigma must be positive", gene.name);
            }
            Locus::LogOffset { floor, sigma } | Locus::SignedLogOffset { floor, sigma } => {
                assert!(sigma > 0.0, "{}: sigma must be positive", gene.name);
                assert!(floor > 0.0, "{}: floor must be positive", gene.name);
            }
            Locus::Choice { count } => {
                assert!(
                    count >= 2,
                    "{}: a choice needs at least two values",
                    gene.name
                );
            }
        }
    }
}

/// Genes whose domain includes negative values cannot use a magnitude-only
/// scale without losing the sign, and genes that are strictly non-negative do
/// not need a signed one.
#[test]
fn signed_scales_are_used_exactly_where_the_domain_is_signed() {
    for (gene, field) in GENES.iter().zip(Sound::FIELDS.iter()) {
        let domain_is_signed = field.min < 0.0;
        let locus_is_signed = matches!(gene.locus, Locus::SignedLogOffset { .. });
        if domain_is_signed {
            assert!(
                locus_is_signed || matches!(gene.locus, Locus::Linear { .. }),
                "{}: signed domain needs a signed or linear locus",
                gene.name
            );
        } else {
            assert!(
                !locus_is_signed,
                "{}: non-negative domain does not need a signed locus",
                gene.name
            );
        }
    }
}

use rfxr::core::Prng;
use rfxr::pfxr::{mutate, sound_from_template, MutationConfig, Template};

/// Every continuous gene set to the middle of its domain.
///
/// The drift test must start from an interior point. A gene sitting on a bound
/// can only move inward, so its displacement is legitimately one-signed and
/// would look like the bias we are testing for.
fn midpoint_sound() -> Sound {
    let mut sound = sound_from_template(Template::Laser, 42);
    for (index, field) in Sound::FIELDS.iter().enumerate() {
        if matches!(field.kind, FieldKind::Range) {
            sound.set(index, (field.min + field.max) / 2.0);
        }
    }
    sound
}

/// Every pfxr template. Mutation properties are template-dependent — a gene can
/// be frozen at whatever value one particular template happens to leave it at —
/// so tests that guard those properties sweep all of them.
const ALL_TEMPLATES: [Template; 11] = [
    Template::Default,
    Template::Pickup,
    Template::Laser,
    Template::Jump,
    Template::Fall,
    Template::Powerup,
    Template::Explosion,
    Template::Blip,
    Template::Hit,
    Template::Fart,
    Template::Random,
];

fn continuous_indices() -> impl Iterator<Item = usize> {
    (0..GENES.len()).filter(|&i| !matches!(GENES[i].locus, Locus::Choice { .. }))
}

/// THE REGRESSION TEST. The previous implementation added an identical, signed
/// delta on every call, so a sound marched in one direction until it pinned
/// against a bound. Each gene's mean displacement must be ~0.
#[test]
fn no_gene_drifts_in_one_direction() {
    let base = midpoint_sound();
    let cfg = MutationConfig {
        gene_probability: 1.0,
        ..MutationConfig::default()
    };
    let samples = 1000;

    for index in continuous_indices() {
        let mut sum = 0.0;
        let mut sum_abs = 0.0;
        for seed in 0..samples {
            let mut rng = Prng::new(10_000 + seed);
            let moved = mutate(&base, &mut rng, &cfg);
            let delta = moved.get(index) - base.get(index);
            sum += delta;
            sum_abs += delta.abs();
        }
        let mean = sum / f64::from(samples);
        let mean_abs = sum_abs / f64::from(samples);
        assert!(mean_abs > 0.0, "{}: never moved", GENES[index].name);
        assert!(
            mean.abs() <= 0.25 * mean_abs,
            "{} drifts: mean {mean}, mean absolute {mean_abs}",
            GENES[index].name
        );
    }
}

/// THE REGRESSION TEST. `clamp` made both bounds absorbing: the previous
/// implementation drove decayTime to 0 and it never left.
#[test]
fn bounds_are_not_absorbing() {
    let cfg = MutationConfig {
        gene_probability: 1.0,
        ..MutationConfig::default()
    };

    for index in continuous_indices() {
        let field = Sound::FIELDS[index];
        let mut at_max = midpoint_sound();
        at_max.set(index, field.max);

        let mut inward = 0;
        for seed in 0..400 {
            let mut rng = Prng::new(20_000 + seed);
            if mutate(&at_max, &mut rng, &cfg).get(index) < field.max {
                inward += 1;
            }
        }
        assert!(
            inward >= 160,
            "{}: only {inward}/400 mutations left max",
            GENES[index].name
        );

        // A clamping implementation leaves `max` on roughly half of single
        // mutations, so the inward-move count above cannot tell reflection from
        // clamping. What separates them is how long a value STAYS at the bound:
        // reflection essentially never lingers there, clamping does. Measured over
        // several seeds so a lucky one cannot hide a regression.
        let mut pinned_steps = 0;
        let mut total_steps = 0;
        for seed in 0..20 {
            let mut sound = at_max;
            let mut rng = Prng::new(60_000 + seed);
            for _ in 0..50 {
                sound = mutate(&sound, &mut rng, &cfg);
                if (sound.get(index) - field.max).abs() < f64::EPSILON {
                    pinned_steps += 1;
                }
                total_steps += 1;
            }
        }
        let pinned_fraction = f64::from(pinned_steps) / f64::from(total_steps);
        assert!(
            pinned_fraction < 0.02,
            "{}: spent {:.1}% of the walk pinned at max — bounds are absorbing",
            GENES[index].name,
            pinned_fraction * 100.0
        );
    }
}

/// THE REGRESSION TEST. Only 3 of 22 parameters had any mutation defined.
///
/// Swept over every template, not just one: the failure mode is a gene frozen at
/// whatever value a template leaves it at, which is a property of the starting
/// sound, so a single template can only ever prove it for that sound.
#[test]
fn every_continuous_gene_can_move() {
    let cfg = MutationConfig::default();

    for (t, template) in ALL_TEMPLATES.iter().enumerate() {
        let base = sound_from_template(*template, 42);
        let mut moved = [false; GENES.len()];

        for seed in 0..200 {
            let mut rng = Prng::new(40_000 + (t as u32) * 1000 + seed);
            let candidate = mutate(&base, &mut rng, &cfg);
            for index in 0..GENES.len() {
                if (candidate.get(index) - base.get(index)).abs() > f64::EPSILON {
                    moved[index] = true;
                }
            }
        }

        for index in continuous_indices() {
            assert!(
                moved[index],
                "{} never moved in 200 mutations from {template:?}",
                GENES[index].name
            );
        }
    }
}

#[test]
fn out_of_domain_input_cannot_produce_non_finite_output() {
    // `mutate` is reachable from the wasm C-ABI, which deserialises untrusted
    // JSON, and `Sound::set` performs no validation. `libm::log` of a value
    // below -floor is NaN, and NaN survives both `finalise`'s comparisons and
    // `f64::clamp`. Before this was clamped, `frequency: -30` produced
    // `"frequency":null` on 6 of 40 seeds, which the page then failed to parse
    // and silently reset every parameter to its default.
    let cfg = MutationConfig {
        gene_probability: 1.0,
        ..MutationConfig::default()
    };

    // Continuous genes only: a `Choice` gene is held verbatim under the default
    // config — `mutate` copies it rather than perturbing it — so a hostile
    // `waveForm` is the caller's own value coming back out, not something this
    // operator produced.
    for index in continuous_indices() {
        let field = Sound::FIELDS[index];
        for hostile in [-1.0e9, -1000.0, -30.0, 1.0e9, f64::MAX] {
            let mut sound = sound_from_template(Template::Laser, 42);
            sound.set(index, hostile);

            for seed in 0..40 {
                let mut rng = Prng::new(70_000 + seed);
                let moved = mutate(&sound, &mut rng, &cfg);
                let v = moved.get(index);
                assert!(
                    v.is_finite(),
                    "{} produced {v} from hostile input {hostile}",
                    GENES[index].name
                );
                assert!(
                    v >= field.min && v <= field.max,
                    "{} produced {v} outside {}..{} from hostile input {hostile}",
                    GENES[index].name,
                    field.min,
                    field.max
                );
            }
        }
    }
}

#[test]
fn mutation_is_deterministic() {
    let base = sound_from_template(Template::Powerup, 1337);
    let cfg = MutationConfig::default();

    let mut a_rng = Prng::new(5);
    let a = mutate(&base, &mut a_rng, &cfg);
    let mut b_rng = Prng::new(5);
    let b = mutate(&base, &mut b_rng, &cfg);

    assert_eq!(a, b);
}

/// Repeated clicks must differ. The previous implementation reused one seed, so
/// every click applied the same delta.
#[test]
fn successive_mutations_differ() {
    let base = sound_from_template(Template::Laser, 42);
    let cfg = MutationConfig {
        gene_probability: 1.0,
        ..MutationConfig::default()
    };
    let mut rng = Prng::new(11);

    let first = mutate(&base, &mut rng, &cfg);
    let second = mutate(&first, &mut rng, &cfg);
    let third = mutate(&second, &mut rng, &cfg);

    // Deltas between successive states must not be identical, which is exactly
    // what a frozen seed produced.
    for index in continuous_indices() {
        let d1 = first.get(index) - base.get(index);
        let d2 = second.get(index) - first.get(index);
        let d3 = third.get(index) - second.get(index);
        assert!(
            (d1 - d2).abs() > f64::EPSILON || (d2 - d3).abs() > f64::EPSILON,
            "{}: identical deltas {d1}, {d2}, {d3}",
            GENES[index].name
        );
    }
}

#[test]
fn mutation_respects_bounds_and_grid() {
    let templates = ALL_TEMPLATES;
    let cfg = MutationConfig {
        gene_probability: 1.0,
        ..MutationConfig::default()
    };

    for (t, template) in templates.iter().enumerate() {
        let mut sound = sound_from_template(*template, 42);
        let mut rng = Prng::new(50_000 + t as u32);

        for _ in 0..900 {
            sound = mutate(&sound, &mut rng, &cfg);
            for (index, field) in Sound::FIELDS.iter().enumerate() {
                let v = sound.get(index);
                assert!(
                    v >= field.min && v <= field.max,
                    "{} out of range: {v} not in {}..{}",
                    field.name,
                    field.min,
                    field.max
                );
                let off_grid = (v / field.step - (v / field.step).round()).abs() * field.step;
                assert!(
                    off_grid <= field.step / 1000.0,
                    "{} off grid: {v} with step {}",
                    field.name,
                    field.step
                );
            }
        }
    }
}

#[test]
fn structural_genes_are_held_by_default() {
    let base = sound_from_template(Template::Laser, 42);
    let cfg = MutationConfig::default();
    let mut rng = Prng::new(13);

    let mut sound = base;
    for _ in 0..1000 {
        sound = mutate(&sound, &mut rng, &cfg);
        assert!(
            (sound.wave_form - base.wave_form).abs() < f64::EPSILON,
            "waveForm changed under the default config"
        );
    }
}

#[test]
fn structural_genes_change_when_enabled() {
    let base = sound_from_template(Template::Laser, 42);
    let cfg = MutationConfig {
        mutate_structural: true,
        ..MutationConfig::default()
    };
    let mut rng = Prng::new(17);

    let mut seen = [false; 4];
    for _ in 0..50 {
        let moved = mutate(&base, &mut rng, &cfg);

        // Each call mutates `base` independently, so two consecutive results may
        // legitimately coincide. What must always hold is that a structural
        // mutation never re-picks the value it was drawn from, and never leaves
        // the domain.
        assert!(
            (moved.wave_form - base.wave_form).abs() > f64::EPSILON,
            "structural mutation re-picked the current value"
        );
        assert!((0.0..=3.0).contains(&moved.wave_form));

        seen[moved.wave_form as usize] = true;
    }

    // All three alternatives to `base` should appear across 50 draws; requiring
    // two keeps this from depending on the seed.
    let distinct = seen.iter().filter(|&&s| s).count();
    assert!(
        distinct >= 2,
        "structural mutation is not exploring: {distinct} distinct values"
    );
}

/// A Mutate click that changes nothing reads as a broken button, and there are
/// two ways for it to happen: no gene is selected at all (`0.85^21` is about 3%
/// of calls at the default probability), or a selected gene's perturbation
/// quantises back to where it started.
#[test]
fn mutation_always_changes_something() {
    let base = sound_from_template(Template::Laser, 42);
    let cfg = MutationConfig::default();
    let mut rng = Prng::new(4242);

    for call in 0..3000 {
        let moved = mutate(&base, &mut rng, &cfg);
        assert_ne!(moved, base, "call {call} changed nothing");
    }
}

/// The guarantee is a UI affordance, not a property of the operator, so it must
/// be switchable off — a sampler that needs an unbiased distribution should not
/// have single-gene changes over-represented. This also demonstrates that the
/// no-op case the guarantee exists for is real rather than theoretical.
#[test]
fn the_change_guarantee_can_be_disabled() {
    let base = sound_from_template(Template::Laser, 42);
    let cfg = MutationConfig {
        guarantee_change: false,
        ..MutationConfig::default()
    };
    let mut rng = Prng::new(4242);

    let no_ops = (0..3000)
        .filter(|_| mutate(&base, &mut rng, &cfg) == base)
        .count();

    assert!(
        no_ops > 0,
        "expected some no-op calls with the guarantee disabled"
    );
}
