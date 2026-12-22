//! Kept out of `heap.rs` deliberately: that file installs a tracking
//! `#[global_allocator]` with shared statics, and a second `#[test]` in the same
//! binary runs concurrently and corrupts the measurements. Separate file,
//! separate binary, ordinary allocator.

/// The build-time tables must be bit-identical to the runtime-built ones, or the
/// embedded build silently renders different audio from the default build.
#[test]
#[cfg(all(feature = "pfxr", feature = "embedded"))]
fn generated_tables_match_runtime_tables() {
    use rfxr::pfxr::{build_tables_for_test, static_tables_for_test, WaveForm};
    for wave in [WaveForm::Sawtooth, WaveForm::Square, WaveForm::Triangle] {
        let built = build_tables_for_test(wave, 44100.0);
        let generated = static_tables_for_test(wave);
        for (o, (b, g)) in built.iter().zip(generated.iter()).enumerate() {
            for (i, (bv, gv)) in b.iter().zip(g.iter()).enumerate() {
                assert_eq!(bv, gv, "{wave:?} octave {o} slot {i}");
            }
        }
    }
}
