//! Generates pfxr's octave wavetables into flash for the `embedded` feature.
//! No-op otherwise, so default builds pay nothing.

#[path = "src/pfxr/tables_gen.rs"]
mod tables_gen;

use std::io::Write;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/pfxr/tables_gen.rs");

    if std::env::var("CARGO_FEATURE_EMBEDDED").is_err() {
        return;
    }

    let out = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("pfxr_tables.rs");
    let mut f = std::io::BufWriter::new(std::fs::File::create(&out).unwrap());

    // Sine is excluded: after the sine-skip change it never reads a table.
    for (name, wave) in [
        ("SAWTOOTH", tables_gen::WaveForm::Sawtooth),
        ("SQUARE", tables_gen::WaveForm::Square),
        ("TRIANGLE", tables_gen::WaveForm::Triangle),
    ] {
        // These are round-trip f64 literals ({v:?}), not hand-written source:
        // some coincide with well-known constants (clippy::approx_constant),
        // and clippy also wants digit separators every three digits
        // (clippy::unreadable_literal) on values this long. Neither applies
        // to numbers a program wrote, so both are silenced for these
        // generated statics specifically rather than crate-wide.
        writeln!(
            f,
            "#[allow(clippy::approx_constant, clippy::unreadable_literal)]"
        )
        .unwrap();
        writeln!(
            f,
            "pub static {name}: [[f64; {}]; {}] = [",
            tables_gen::TABLE_SIZE,
            tables_gen::NUM_TABLES
        )
        .unwrap();
        // One octave at a time into a single reused heap buffer — the whole
        // bank is 180,224 B and `build_octave_table` deliberately never
        // materialises it, so the runtime path can run on a 512 KB device.
        let mut octave_buf = vec![0.0f64; tables_gen::TABLE_SIZE];
        for octave in 0..tables_gen::NUM_TABLES {
            tables_gen::build_octave_table(wave, 44100.0, octave, &mut octave_buf);
            write!(f, "  [").unwrap();
            for v in &octave_buf {
                // Round-trip exactly: {:?} on f64 prints enough digits to parse back
                // to the identical bit pattern.
                write!(f, "{v:?},").unwrap();
            }
            writeln!(f, "],").unwrap();
        }
        writeln!(f, "];").unwrap();
    }
}
