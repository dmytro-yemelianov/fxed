//! Generates sample WAV files for all bfxr sound generators.
//!
//! Run with: `cargo run --example generate_bfxr --all-features`

use std::fs::{create_dir_all, File};
use std::io::Write;

use rfxr::bfxr::{render_generator, Generator};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    create_dir_all("out")?;

    for generator in Generator::ALL {
        let seed = 42;
        let buffer = render_generator(generator, seed);
        let wav_bytes = buffer.to_wav();
        let duration = buffer.samples.len() as f64 / f64::from(buffer.sample_rate);

        let filename = format!("out/bfxr_{}.wav", generator.name());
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
