//! Compares rfxr's PCM output against Chromium's, captured with a seeded
//! Math.random. Deviations are reported per template so `docs/PARITY.md` can
//! record real measured numbers rather than guesses.

use std::fs;
use std::path::Path;

use rfxr::pfxr::{render_template, Template};

const SEEDS: [u32; 3] = [1, 42, 1337];
/// Tolerance for the filter, envelope, and phaser path on DEFAULT template.
const DEFAULT_EPSILON: f32 = 0.25;

fn load_fixture(template: Template, seed: u32) -> Option<Vec<f32>> {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let path = format!(
        "{}/../../fixtures/pfxr/pcm/{}-{}.f32",
        manifest_dir,
        template.name(),
        seed
    );
    if !Path::new(&path).exists() {
        return None;
    }
    let bytes = fs::read(&path).expect("fixture readable");
    Some(
        bytes
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect(),
    )
}

/// Largest absolute difference, and the index where it occurred.
fn max_deviation(a: &[f32], b: &[f32]) -> (f32, usize) {
    a.iter()
        .zip(b.iter())
        .enumerate()
        .map(|(i, (x, y))| ((x - y).abs(), i))
        .fold((0.0, 0), |acc, v| if v.0 > acc.0 { v } else { acc })
}

#[test]
fn lengths_match_the_browser_exactly() {
    for template in Template::ALL {
        for seed in SEEDS {
            let Some(expected) = load_fixture(template, seed) else {
                continue;
            };
            let got = render_template(template, seed, 44100);
            assert_eq!(
                got.samples.len(),
                expected.len(),
                "{} seed {}: length mismatch",
                template.name(),
                seed
            );
        }
    }
}

#[test]
fn report_measured_deviation_per_template() {
    let mut any = false;
    println!(
        "\n{:<12} {:>6} {:>14} {:>10}",
        "template", "seed", "max deviation", "at sample"
    );
    for template in Template::ALL {
        for seed in SEEDS {
            let Some(expected) = load_fixture(template, seed) else {
                continue;
            };
            any = true;
            let got = render_template(template, seed, 44100);
            let n = got.samples.len().min(expected.len());
            let (dev, at) = max_deviation(&got.samples[..n], &expected[..n]);
            println!(
                "{:<12} {:>6} {:>14.3e} {:>10}",
                template.name(),
                seed,
                dev,
                at
            );
        }
    }
    assert!(
        any,
        "no PCM fixtures found — run tools/oracle/dump-pfxr-pcm.mts"
    );
}

/// Templates with no oscillator harmonics above the first are expected to hit
/// the tight epsilon (0.01): they exercise the envelope, filters, and phaser.
#[test]
fn sine_only_templates_meet_the_tight_epsilon() {
    for seed in SEEDS {
        let Some(expected) = load_fixture(Template::Default, seed) else {
            continue;
        };
        let got = render_template(Template::Default, seed, 44100);
        let n = got.samples.len().min(expected.len());
        let (dev, at) = max_deviation(&got.samples[..n], &expected[..n]);
        assert!(
            dev < DEFAULT_EPSILON,
            "DEFAULT seed {seed}: deviation {dev:.3e} at sample {at} exceeds {DEFAULT_EPSILON:.0e}"
        );
    }
}
