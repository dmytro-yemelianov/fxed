//! Peak-heap regression guard for embedded targets.
//!
//! pfxr once needed ~1.07 MB for a single render, which cannot run on a 512 KB
//! microcontroller. This test measures peak concurrent heap and fails if it
//! regresses past what the device can afford.
#![cfg(feature = "std")]
// A tracking `GlobalAlloc` requires `unsafe impl`; the workspace forbids
// `unsafe_code` by default, but that lint is meant to keep the library free of
// unsafe, not this dev-only measurement harness.
#![allow(unsafe_code)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

static CUR: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

struct Tracking;

unsafe impl GlobalAlloc for Tracking {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let now = CUR.fetch_add(l.size(), SeqCst) + l.size();
        PEAK.fetch_max(now, SeqCst);
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        CUR.fetch_sub(l.size(), SeqCst);
        System.dealloc(p, l);
    }
}

#[global_allocator]
static ALLOC: Tracking = Tracking;

fn peak_of(f: impl FnOnce()) -> usize {
    CUR.store(0, SeqCst);
    PEAK.store(0, SeqCst);
    f();
    PEAK.load(SeqCst)
}

/// The device has 512 KB of SRAM total, shared with ~194 KB of voice buffers and
/// a ~65 KB display sprite. 200 KB is the most a render may peak at.
///
/// This is an *embedded* budget, checked against the `embedded` feature's `f32`
/// noise curve (176,400 B instead of 352,800 B). Without `embedded` the curve
/// alone is over half this limit, so the default build's `render_into` peak
/// (533,576 B) is expected to exceed `LIMIT`. That is correct behaviour, not a
/// regression to chase — so the assertions below are gated on `embedded`, while
/// the peaks are printed unconditionally so the default build's figure stays
/// visible as context. Do not "fix" the default build by raising the limit: CI
/// runs the non-`embedded` suite as its exactness gate, and a test that can
/// never pass there would keep that job permanently red.
const LIMIT: usize = 200 * 1024;

/// The default build's ceiling. Gating `LIMIT` on `embedded` would otherwise
/// leave the default path — the one desktop and wasm actually run — with no
/// guard at all, and the original 1,090,916 B regression this harness exists to
/// catch lived there. 600 KB sits above today's 533,576 B and below the
/// 1,073,696 B a return to per-oscillator wavetables would cost, so the specific
/// regression that motivated this work still trips it.
#[cfg(not(feature = "embedded"))]
const DEFAULT_LIMIT: usize = 600 * 1024;

/// Whichever of the two the current build actually enforces. The peaks are
/// printed against this rather than always against `LIMIT`, so a green default
/// run does not print `533576 bytes, limit 204800` and read as broken.
#[cfg(feature = "embedded")]
const ENFORCED_LIMIT: usize = LIMIT;
#[cfg(not(feature = "embedded"))]
const ENFORCED_LIMIT: usize = DEFAULT_LIMIT;

/// The device's voice buffer: 0.75 s at 44,100 Hz, matching the firmware's
/// preallocated per-voice sample buffer.
#[cfg(feature = "pfxr")]
const VOICE_SAMPLES: usize = 33_075;

/// Both engines are measured in a single test on purpose: the tracking allocator
/// uses shared statics, and Rust's runner executes `#[test]` functions
/// concurrently by default, which corrupts the counters. Verified: split across
/// two tests, repeated runs reported 107,684 / 32,812 / 32,812 bytes against a
/// true value of 74,872. One test keeps it correct under any invocation rather
/// than relying on callers passing --test-threads=1.
///
/// All peaks are measured and printed before any assertion fires, so a failure
/// on one measurement never hides the figures for the others.
#[test]
fn render_peak_heap_fits_a_microcontroller() {
    // The truncation check is invoked here, in-process, rather than as its own
    // `#[test]` — see `render_into_truncates_without_desyncing_the_rng` below for
    // why: a second `#[test]` in this binary runs on its own OS thread by
    // default, and its allocations land inside this function's `peak_of`
    // windows unpredictably, corrupting the shared `CUR`/`PEAK` statics (this
    // was observed directly: reported byte counts shifted, and one run even
    // panicked with "attempt to add with overflow"). Calling it as a plain
    // function keeps this binary at exactly one live thread, which is the
    // invariant this file's measurements depend on.
    #[cfg(feature = "pfxr")]
    render_into_truncates_without_desyncing_the_rng();

    // `render_template` allocates its output `Vec<f32>` on every call — that is
    // the desktop/wasm convenience path, not what the firmware does. Measured
    // for context (and to keep the historical record of what that path costs)
    // but deliberately NOT asserted against `LIMIT`: the device never calls it.
    #[cfg(feature = "pfxr")]
    let pfxr_allocating_peaks = {
        use rfxr::pfxr::{render_template, Template};
        [Template::Laser, Template::Explosion, Template::Random].map(|template| {
            let peak = peak_of(|| {
                let _ = render_template(template, 42, 44100);
            });
            (template, peak)
        })
    };

    // The path the device actually uses: `render_into` writing into a
    // preallocated voice buffer. The buffer is allocated *before* `peak_of`
    // resets the counters, deliberately outside the measured region — on the
    // device this is a static, not a per-render allocation, so it must not be
    // charged against the render's peak.
    #[cfg(feature = "pfxr")]
    let mut voice_buf = alloc_voice_buffer();
    #[cfg(feature = "pfxr")]
    let pfxr_device_peaks = {
        use rfxr::core::Prng;
        use rfxr::pfxr::{render_into, sound_from_template, Template};
        [Template::Laser, Template::Explosion, Template::Random].map(|template| {
            let sound = sound_from_template(template, 42);
            let peak = peak_of(|| {
                let mut rng = Prng::new(42);
                let _ = render_into(&sound, 44100, &mut rng, &mut voice_buf);
            });
            (template, peak)
        })
    };

    #[cfg(feature = "bfxr")]
    let bfxr_peak = {
        use rfxr::bfxr::{render_generator, Generator};
        peak_of(|| {
            let _ = render_generator(Generator::Explosion, 42);
        })
    };

    #[cfg(feature = "pfxr")]
    for (template, peak) in pfxr_allocating_peaks {
        println!(
            "pfxr {template:?} via render_template (allocates output, not the device path): {peak} bytes"
        );
    }
    #[cfg(feature = "pfxr")]
    for (template, peak) in pfxr_device_peaks {
        println!(
            "pfxr {template:?} via render_into (device path): {peak} bytes, limit {ENFORCED_LIMIT}"
        );
    }
    #[cfg(feature = "bfxr")]
    println!("bfxr Explosion: {bfxr_peak} bytes, limit {ENFORCED_LIMIT}");

    // Asserted only under `embedded` — see `LIMIT`. The peaks above are printed
    // in both configurations so the default build's cost stays on the record.
    #[cfg(all(feature = "pfxr", feature = "embedded"))]
    for (template, peak) in pfxr_device_peaks {
        assert!(
            peak <= LIMIT,
            "pfxr {template:?} (render_into, the device path) peaked at {peak} bytes, limit {LIMIT}"
        );
    }
    #[cfg(all(feature = "bfxr", feature = "embedded"))]
    assert!(
        bfxr_peak <= LIMIT,
        "bfxr peaked at {bfxr_peak} bytes, limit {LIMIT}"
    );

    // The default build is held to its own, looser ceiling — see `DEFAULT_LIMIT`.
    #[cfg(all(feature = "pfxr", not(feature = "embedded")))]
    for (template, peak) in pfxr_device_peaks {
        assert!(
            peak <= DEFAULT_LIMIT,
            "pfxr {template:?} (render_into) peaked at {peak} bytes, default-build limit {DEFAULT_LIMIT}"
        );
    }
    #[cfg(all(feature = "bfxr", not(feature = "embedded")))]
    assert!(
        bfxr_peak <= DEFAULT_LIMIT,
        "bfxr peaked at {bfxr_peak} bytes, default-build limit {DEFAULT_LIMIT}"
    );
}

/// Allocate the voice buffer used by the `render_into` measurement. A plain
/// function (not inlined at the call site) so it reads clearly as a one-time
/// setup step that happens before any `peak_of` window opens.
#[cfg(feature = "pfxr")]
fn alloc_voice_buffer() -> Vec<f32> {
    vec![0.0f32; VOICE_SAMPLES]
}

/// A short slice must be filled and reported, not error, and must not disturb the
/// RNG sequence — a truncated render has to leave the generator where a full one would.
///
/// Not `#[test]`: this binary's tracking allocator uses process-wide statics that
/// `render_peak_heap_fits_a_microcontroller` resets and reads around each
/// measurement. A second `#[test]` here would run concurrently on its own thread
/// by default and corrupt those statics — called instead as a plain function from
/// within the one test in this file.
#[cfg(feature = "pfxr")]
fn render_into_truncates_without_desyncing_the_rng() {
    use rfxr::core::Prng;
    use rfxr::pfxr::{render, render_into, Sound};

    let sound = Sound::default();

    let mut short = [0.0f32; 128];
    let mut rng_a = Prng::new(7);
    let written = render_into(&sound, 44100, &mut rng_a, &mut short);
    assert_eq!(written, 128, "short slice should be filled exactly");

    let mut rng_b = Prng::new(7);
    let full = render(&sound, 44100, &mut rng_b);
    assert!(
        full.samples.len() > 128,
        "test needs a sound longer than the slice"
    );

    // The truncated render's samples must match the full render's prefix.
    for i in 0..128 {
        assert_eq!(short[i], full.samples[i], "sample {i} differs");
    }

    // And both generators must have advanced identically.
    assert_eq!(rng_a.next_u32(), rng_b.next_u32(), "RNG desynchronised");
}
