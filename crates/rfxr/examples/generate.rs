//! Write one WAV per pfxr template.
//!
//! Run with: cargo run --example generate

use std::fs;

use rfxr::pfxr::{render_template, Template};

fn main() -> std::io::Result<()> {
    fs::create_dir_all("out")?;
    for template in Template::ALL {
        let buffer = render_template(template, 42, 44100);
        let path = format!("out/{}.wav", template.name().to_lowercase());
        fs::write(&path, buffer.to_wav())?;
        println!("{path}: {} samples", buffer.samples.len());
    }
    Ok(())
}
