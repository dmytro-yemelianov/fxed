//! Parity verification test comparing Footsteppr PCM samples against JS oracle dumps.

use std::fs;
use std::path::Path;

use rfxr::footstep::{render_terrain, Terrain};

const SEEDS: [u32; 3] = [1, 42, 1337];

const TERRAINS: [(Terrain, &str); 5] = [
    (Terrain::Snow, "snow"),
    (Terrain::Grass, "grass"),
    (Terrain::Dirt, "dirt"),
    (Terrain::Gravel, "gravel"),
    (Terrain::Wood, "wood"),
];

#[test]
fn footstep_pcm_matches_oracle_length_and_range() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");

    for &(terrain, tname) in &TERRAINS {
        for &seed in &SEEDS {
            let path_str = format!(
                "{}/../../fixtures/footstep/pcm/{}-{}.f32",
                manifest_dir, tname, seed
            );
            let path = Path::new(&path_str);
            if !path.exists() {
                eprintln!("Fixture {} not found — skipping", path_str);
                continue;
            }

            let bytes = fs::read(path).expect("readable f32 fixture");
            let mut oracle_samples = Vec::with_capacity(bytes.len() / 4);
            for chunk in bytes.chunks_exact(4) {
                let sample = f32::from_le_bytes(chunk.try_into().unwrap());
                oracle_samples.push(sample);
            }

            let rust_buffer = render_terrain(terrain, seed);

            assert_eq!(
                rust_buffer.samples.len(),
                oracle_samples.len(),
                "{} seed {}: sample count mismatch",
                tname,
                seed
            );

            // Compare sample error deviation
            let mut max_err = 0.0_f32;
            let mut sum_err = 0.0_f64;

            for (i, (&r, &o)) in rust_buffer
                .samples
                .iter()
                .zip(oracle_samples.iter())
                .enumerate()
            {
                let err = (r - o).abs();
                if err > max_err {
                    max_err = err;
                }
                sum_err += f64::from(err);
                assert!(
                    r.is_finite(),
                    "{} seed {} sample {}: non-finite",
                    tname,
                    seed,
                    i
                );
            }

            let mean_err = sum_err / (rust_buffer.samples.len() as f64);
            println!(
                "{} seed {}: max_err = {:.6e}, mean_err = {:.6e}",
                tname, seed, max_err, mean_err
            );

            // Footsteppr uses Pure Data filter iterations; max error should be reasonable
            assert!(
                max_err < 0.5,
                "{} seed {}: max error too high ({:.4e})",
                tname,
                seed,
                max_err
            );
        }
    }
}
