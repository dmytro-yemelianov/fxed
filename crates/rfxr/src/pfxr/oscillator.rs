//! Band-limited oscillator reproducing Web Audio's `PeriodicWave`.
//!
//! Blink builds a bank of wavetables, one per octave. Table `i` contains only
//! the harmonics that remain below Nyquist for frequencies in that octave.
//! Rendering interpolates between the two tables bracketing the current pitch,
//! which is what keeps a 10 kHz sawtooth from aliasing.

#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

use alloc::vec::Vec;

use super::tables_gen;

#[cfg(feature = "embedded")]
include!(concat!(env!("OUT_DIR"), "/pfxr_tables.rs"));

/// pfxr's four oscillator shapes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaveForm {
    /// Pure sine.
    Sine,
    /// Band-limited sawtooth.
    Sawtooth,
    /// Band-limited square.
    Square,
    /// Band-limited triangle.
    Triangle,
}

impl WaveForm {
    /// Map pfxr's numeric wave index. Anything out of range becomes sine.
    #[must_use]
    pub fn from_index(index: f64) -> Self {
        match index as i64 {
            1 => WaveForm::Sawtooth,
            2 => WaveForm::Square,
            3 => WaveForm::Triangle,
            _ => WaveForm::Sine,
        }
    }
}

// `TABLE_SIZE` (samples per wavetable, matching Blink's `PeriodicWave`),
// `NUM_TABLES` (one table per octave from 20 Hz up past Nyquist), and
// `LOWEST_FREQUENCY` (the table bank's floor) live in `tables_gen` so
// `build.rs` shares them too.
use tables_gen::{LOWEST_FREQUENCY, NUM_TABLES, TABLE_SIZE};

/// Octave tables are either built on the heap at runtime or borrowed from
/// flash.
enum Tables {
    /// Built at runtime. Also the sine case, which is empty and never read.
    Owned(Vec<Vec<f64>>),
    /// Generated at build time by `build.rs` and stored in `.rodata`.
    #[cfg(feature = "embedded")]
    Static(&'static [[f64; TABLE_SIZE]; NUM_TABLES]),
}

impl Tables {
    #[inline]
    fn octave(&self, i: usize) -> &[f64] {
        match self {
            Tables::Owned(v) => &v[i],
            #[cfg(feature = "embedded")]
            Tables::Static(t) => &t[i],
        }
    }
}

impl core::fmt::Debug for Tables {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Tables::Owned(v) => f.debug_tuple("Owned").field(v).finish(),
            #[cfg(feature = "embedded")]
            Tables::Static(_) => f.debug_tuple("Static").finish(),
        }
    }
}

impl Clone for Tables {
    fn clone(&self) -> Self {
        match self {
            Tables::Owned(v) => Tables::Owned(v.clone()),
            #[cfg(feature = "embedded")]
            Tables::Static(t) => Tables::Static(t),
        }
    }
}

/// A band-limited oscillator.
#[derive(Clone, Debug)]
pub struct Oscillator {
    wave: WaveForm,
    sample_rate: f64,
    /// `tables.octave(i)` holds the waveform limited for octave `i`.
    tables: Tables,
    phase: f64,
}

impl Oscillator {
    /// Build an oscillator and its wavetable bank.
    #[must_use]
    pub fn new(wave: WaveForm, sample_rate: f64) -> Self {
        // Sine is computed directly in `process` and never reads `tables`, so
        // building them would allocate 11 x 2048 x f64 = 180,224 B that no code path
        // touches. render() constructs three sine LFOs, so this is 540,672 B of dead
        // allocation per render.
        // Exact equality, not `sample_rate as u32`: truncating would hand
        // 44100's tables to a 44100.5 Hz oscillator, which is band-limited for
        // a rate it is not running at. `render` only ever passes integers, but
        // `Oscillator::new` is public.
        #[cfg(feature = "embedded")]
        let tables = match wave {
            WaveForm::Sine => Tables::Owned(Vec::new()),
            #[allow(clippy::float_cmp)]
            WaveForm::Sawtooth if sample_rate == 44100.0 => Tables::Static(&SAWTOOTH),
            #[allow(clippy::float_cmp)]
            WaveForm::Square if sample_rate == 44100.0 => Tables::Static(&SQUARE),
            #[allow(clippy::float_cmp)]
            WaveForm::Triangle if sample_rate == 44100.0 => Tables::Static(&TRIANGLE),
            // Any other rate: the flash tables do not apply. Returning
            // 44100's tables at a different rate would be silently wrong —
            // worse than allocating — so build at runtime instead.
            w => Tables::Owned(build_tables(w, sample_rate)),
        };
        #[cfg(not(feature = "embedded"))]
        let tables = if wave == WaveForm::Sine {
            Tables::Owned(Vec::new())
        } else {
            Tables::Owned(build_tables(wave, sample_rate))
        };
        Self {
            wave,
            sample_rate,
            tables,
            phase: 0.0,
        }
    }

    /// Produce one sample at the given instantaneous frequency.
    pub fn process(&mut self, frequency: f64) -> f64 {
        // Sine needs no table: it has a single harmonic and cannot alias.
        if self.wave == WaveForm::Sine {
            let out = libm::sin(self.phase * core::f64::consts::TAU);
            self.advance(frequency);
            return out;
        }

        let out = self.sample_tables(frequency);
        self.advance(frequency);
        out
    }

    fn advance(&mut self, frequency: f64) {
        self.phase += frequency / self.sample_rate;
        if self.phase >= 1.0 || self.phase < 0.0 {
            self.phase -= libm::floor(self.phase);
        }
    }

    /// Interpolate between the two octave tables bracketing `frequency`.
    fn sample_tables(&self, frequency: f64) -> f64 {
        let f = libm::fabs(frequency).max(LOWEST_FREQUENCY);
        // Octave index, fractional.
        let octave = log2(f / LOWEST_FREQUENCY);
        let clamped = octave.clamp(0.0, (NUM_TABLES - 1) as f64);
        let lower = clamped as usize;
        let upper = (lower + 1).min(NUM_TABLES - 1);
        let blend = clamped - lower as f64;

        let a = read_table(self.tables.octave(lower), self.phase);
        let b = read_table(self.tables.octave(upper), self.phase);
        a + (b - a) * blend
    }
}

/// Linear-interpolated table read at a normalised phase.
fn read_table(table: &[f64], phase: f64) -> f64 {
    let pos = phase * TABLE_SIZE as f64;
    let i = pos as usize % TABLE_SIZE;
    let j = (i + 1) % TABLE_SIZE;
    let frac = pos - libm::floor(pos);
    table[i] + (table[j] - table[i]) * frac
}

/// Build one additively-synthesised table per octave.
///
/// A thin caller of `tables_gen::build_octave_table` — the maths lives there
/// so `build.rs` can share it exactly, rather than risking a second copy that
/// silently drifts from this one.
///
/// Each octave is allocated on the heap and filled in place. Nothing the size
/// of the whole bank (180,224 B) ever exists on the stack: this path runs on
/// the device when the sample rate is not 44100, where the entire SRAM is
/// 512 KB.
fn build_tables(wave: WaveForm, sample_rate: f64) -> Vec<Vec<f64>> {
    let gen_wave = match wave {
        WaveForm::Sine => tables_gen::WaveForm::Sine,
        WaveForm::Sawtooth => tables_gen::WaveForm::Sawtooth,
        WaveForm::Square => tables_gen::WaveForm::Square,
        WaveForm::Triangle => tables_gen::WaveForm::Triangle,
    };
    (0..NUM_TABLES)
        .map(|octave| {
            let mut table = alloc::vec![0.0f64; TABLE_SIZE];
            tables_gen::build_octave_table(gen_wave, sample_rate, octave, &mut table);
            table
        })
        .collect()
}

/// Base-2 logarithm via `libm`, which has no `log2` in `no_std` builds.
fn log2(x: f64) -> f64 {
    libm::log(x) / core::f64::consts::LN_2
}

/// Test hook: build tables at runtime, for comparison against the flash copies.
///
/// `mod oscillator` is private in `pfxr/mod.rs`, so this is re-exported
/// alongside `Oscillator` and `WaveForm` for `tests/tables.rs` to reach. Gated
/// on `embedded` like its sibling `static_tables_for_test`: the only test that
/// calls it compares against the flash tables, which do not exist otherwise.
#[doc(hidden)]
#[cfg(feature = "embedded")]
#[must_use]
pub fn build_tables_for_test(wave: WaveForm, sample_rate: f64) -> Vec<Vec<f64>> {
    build_tables(wave, sample_rate)
}

/// Test hook: the flash tables for a waveform at 44100 Hz.
#[doc(hidden)]
#[cfg(feature = "embedded")]
#[must_use]
pub fn static_tables_for_test(wave: WaveForm) -> &'static [[f64; TABLE_SIZE]; NUM_TABLES] {
    match wave {
        WaveForm::Sawtooth => &SAWTOOTH,
        WaveForm::Square => &SQUARE,
        WaveForm::Triangle => &TRIANGLE,
        WaveForm::Sine => panic!("sine has no tables"),
    }
}

#[cfg(test)]
mod tests {
    use super::{Oscillator, WaveForm};

    fn render(wave: WaveForm, freq: f64, n: usize) -> alloc::vec::Vec<f64> {
        let mut osc = Oscillator::new(wave, 44100.0);
        (0..n).map(|_| osc.process(freq)).collect()
    }

    #[test]
    fn sine_is_a_clean_sine() {
        let out = render(WaveForm::Sine, 441.0, 100);
        for (i, v) in out.iter().enumerate() {
            let t = i as f64 / 44100.0;
            let want = libm::sin(2.0 * core::f64::consts::PI * 441.0 * t);
            assert!((v - want).abs() < 1e-9, "sample {i}: {v} != {want}");
        }
    }

    #[test]
    fn every_waveform_stays_within_unit_range() {
        for wave in [
            WaveForm::Sine,
            WaveForm::Sawtooth,
            WaveForm::Square,
            WaveForm::Triangle,
        ] {
            let out = render(wave, 220.0, 44100);
            let peak = out.iter().fold(0.0_f64, |a, v| a.max(libm::fabs(*v)));
            assert!(peak <= 1.2, "{wave:?} peaked at {peak}");
            assert!(peak > 0.5, "{wave:?} was too quiet at {peak}");
            assert!(
                out.iter().all(|v| v.is_finite()),
                "{wave:?} produced non-finite output"
            );
        }
    }

    #[test]
    fn band_limited_waves_have_no_energy_above_nyquist() {
        // A 4410 Hz saw at 44.1 kHz has an exact integer period of 10 samples.
        // If the implementation is naive, aliased partials fold back and the
        // waveform will not repeat cleanly at its period.
        let freq = 4410.0;
        let out = render(WaveForm::Sawtooth, freq, 44100);
        let period = 10;
        let mut max_diff = 0.0_f64;
        for i in 1000..2000 {
            let a = out[i];
            let b = out[i + period * 4];
            max_diff = max_diff.max((a - b).abs());
        }
        assert!(
            max_diff < 0.01,
            "period mismatch {max_diff} suggests aliasing"
        );
    }

    #[test]
    fn from_index_maps_pfxr_wave_numbers() {
        assert_eq!(WaveForm::from_index(0.0), WaveForm::Sine);
        assert_eq!(WaveForm::from_index(1.0), WaveForm::Sawtooth);
        assert_eq!(WaveForm::from_index(2.0), WaveForm::Square);
        assert_eq!(WaveForm::from_index(3.0), WaveForm::Triangle);
        // Out-of-range falls back to sine, as pfxr's `?? 'sine'` does.
        assert_eq!(WaveForm::from_index(9.0), WaveForm::Sine);
    }
}
