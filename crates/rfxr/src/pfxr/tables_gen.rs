//! Pure table maths shared by `oscillator::build_tables` (runtime, `no_std`)
//! and `build.rs` (host, generates flash tables for the `embedded` feature).
//!
//! Depends only on `core` and `libm` so `build.rs` can `#[path]`-include this
//! file directly without pulling in the rest of the crate (which needs
//! `alloc` and other crate-local items unavailable to a build script run as
//! its own tiny crate).
#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

/// pfxr's four oscillator shapes.
///
/// This mirrors `oscillator::WaveForm` rather than reusing it, because this
/// module must compile standalone under `build.rs`, without the rest of the
/// crate available.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaveForm {
    /// Pure sine. Never passed to `build_octave_table` — `oscillator.rs`
    /// short-circuits sine before it reaches this module, and `build.rs`
    /// excludes it from the generated tables — but the variant is kept so
    /// `oscillator::WaveForm` maps onto this type completely. Unused from
    /// `build.rs`'s own compilation unit, hence the allow.
    #[allow(dead_code)]
    Sine,
    /// Band-limited sawtooth.
    Sawtooth,
    /// Band-limited square.
    Square,
    /// Band-limited triangle.
    Triangle,
}

/// Samples in each wavetable. Matches Blink's `PeriodicWave` table size.
pub const TABLE_SIZE: usize = 2048;
/// One table per octave from 20 Hz up past Nyquist.
pub const NUM_TABLES: usize = 11;
/// Lowest frequency the table bank covers.
pub const LOWEST_FREQUENCY: f64 = 20.0;

/// Fill `out` with the additively-synthesised table for a single `octave`.
///
/// One octave at a time, into a caller-provided buffer, rather than returning
/// the whole `[[f64; TABLE_SIZE]; NUM_TABLES]` bank by value: that array is
/// 180,224 B and returning it put two live copies on the stack, which
/// overflowed anything under ~384 KB. The `embedded` feature's fallback for
/// sample rates other than 44100 runs on a device with 512 KB of SRAM in
/// total, so it must never materialise the bank on the stack. Callers own the
/// storage — `oscillator.rs` fills heap `Vec`s, `build.rs` reuses one 16 KB
/// buffer — and this module still needs no `alloc`, so `build.rs` can keep
/// `#[path]`-including it as a standalone host module.
///
/// `out` must be `TABLE_SIZE` long.
///
/// # Panics
/// If `out.len() != TABLE_SIZE`.
pub fn build_octave_table(wave: WaveForm, sample_rate: f64, octave: usize, out: &mut [f64]) {
    assert!(out.len() == TABLE_SIZE, "octave buffer must be TABLE_SIZE");
    let nyquist = sample_rate * 0.5;

    // The highest fundamental this table must serve.
    let top_frequency = LOWEST_FREQUENCY * libm::pow(2.0, (octave + 1) as f64);
    let max_harmonic = if top_frequency <= 0.0 {
        1
    } else {
        ((nyquist / top_frequency) as usize).max(1)
    };

    for (i, slot) in out.iter_mut().enumerate() {
        let phase = i as f64 / TABLE_SIZE as f64;
        *slot = additive_sample(wave, phase, max_harmonic);
    }
    normalise(out);
}

/// Sum the harmonic series for `wave`, truncated at `max_harmonic`.
fn additive_sample(wave: WaveForm, phase: f64, max_harmonic: usize) -> f64 {
    let theta = phase * core::f64::consts::TAU;
    let mut sum = 0.0;

    match wave {
        WaveForm::Sine => sum = libm::sin(theta),
        WaveForm::Sawtooth => {
            // sum 1/n * sin(n*theta)
            for n in 1..=max_harmonic {
                let nf = n as f64;
                sum += libm::sin(nf * theta) / nf;
            }
            sum *= 2.0 / core::f64::consts::PI;
        }
        WaveForm::Square => {
            // odd harmonics only, 1/n
            let mut n = 1;
            while n <= max_harmonic {
                let nf = n as f64;
                sum += libm::sin(nf * theta) / nf;
                n += 2;
            }
            sum *= 4.0 / core::f64::consts::PI;
        }
        WaveForm::Triangle => {
            // odd harmonics, 1/n^2, alternating sign
            let mut n = 1;
            let mut sign = 1.0;
            while n <= max_harmonic {
                let nf = n as f64;
                sum += sign * libm::sin(nf * theta) / (nf * nf);
                sign = -sign;
                n += 2;
            }
            sum *= 8.0 / (core::f64::consts::PI * core::f64::consts::PI);
        }
    }

    sum
}

/// Scale a table to unit peak, matching Web Audio's `PeriodicWave`
/// normalisation.
fn normalise(table: &mut [f64]) {
    let peak = table.iter().fold(0.0_f64, |a, v| a.max(libm::fabs(*v)));
    if peak > f64::MIN_POSITIVE {
        for v in table.iter_mut() {
            *v /= peak;
        }
    }
}
