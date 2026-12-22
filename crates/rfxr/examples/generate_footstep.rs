//! Generates sample WAV files for all 5 Footsteppr terrain models.
//!
//! Run with: `cargo run --example generate_footstep --all-features`

use std::fs::{create_dir_all, File};
use std::io::Write;

use rfxr::footstep::{render_terrain, Terrain};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    create_dir_all("out")?;

    for terrain in Terrain::ALL {
        let seed = 42;
        let buffer = render_terrain(terrain, seed);
        let wav_bytes = buffer.to_wav();
        let duration = buffer.samples.len() as f64 / f64::from(buffer.sample_rate);

        let filename = format!("out/footstep_{}.wav", terrain.name());
        let mut file = File::create(&filename)?;
        file.write_all(&wav_bytes)?;

        println!(
            "Wrote {} ({:.2}s, {} samples, peak {:.2})",
            filename,
            duration,
            buffer.samples.len(),
            buffer.peak()
        );
    }

    Ok(())
}
