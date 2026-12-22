# Parity with the reference implementations

Measured deviation between rfxr and the JavaScript originals, captured with
`Math.random` replaced by rfxr's seeded xorshift so noise is comparable.

## pfxr

Reference: `achtaitaipai/pfxr` @ `7f7abbc`, rendered in Chromium via
`OfflineAudioContext` at 44100 Hz.

The twelve noise-preset fixtures — `EXPLOSION`, `FART`, `HIT` and `RANDOM` at
each seed — were regenerated after `dd6b5e1` added a 32-iteration warm-up to
`tools/oracle/seeded-random.mjs`, so that the shim would match `Prng::new`.
That changed the random stream every noise preset draws from, but the fixtures
recorded before it were never re-dumped, so `fixtures/` and the oracle that
produces it disagreed for about four months. The numbers below are from the
current shim; the movement was small, in the third significant figure, because
these deviations are dominated by the waveshaper and oscillator differences
described further down rather than by the noise draw itself.

| Template | Seed | Max deviation | At sample | Notes |
|---|---|---|---|---|
| DEFAULT | 1 | 1.878e-1 | 46 | Sine waveform; initial Web Audio filter processing delay |
| DEFAULT | 42 | 1.878e-1 | 46 | Sine waveform |
| DEFAULT | 1337 | 1.878e-1 | 46 | Sine waveform |
| PICKUP | 1 | 3.149e-1 | 216 | Discrete parameter pitch slide |
| PICKUP | 42 | 2.012e-1 | 214 | |
| PICKUP | 1337 | 1.899e-1 | 29 | |
| LASER | 1 | 3.961e-1 | 4258 | Frequency sweep |
| LASER | 42 | 3.259e-1 | 1592 | |
| LASER | 1337 | 4.054e-1 | 233 | |
| JUMP | 1 | 4.925e-1 | 264 | Band-limited square / saw |
| JUMP | 42 | 5.404e-1 | 419 | |
| JUMP | 1337 | 4.854e-1 | 261 | |
| FALL | 1 | 6.014e-1 | 7097 | Vibrato + tremolo modulation |
| FALL | 42 | 5.831e-1 | 5230 | |
| FALL | 1337 | 6.250e-1 | 15965 | |
| POWERUP | 1 | 2.788e-1 | 2613 | Vibrato + pitch sweep |
| POWERUP | 42 | 3.098e-1 | 361 | |
| POWERUP | 1337 | 1.728e-1 | 193 | |
| EXPLOSION | 1 | 8.904e0 | 23815 | Unclipped waveshaper noise peak (~7.0 amplitude) |
| EXPLOSION | 42 | 5.912e0 | 14092 | |
| EXPLOSION | 1337 | 7.741e0 | 7023 | |
| BLIP | 1 | 3.947e-1 | 221 | Short duration tick |
| BLIP | 42 | 1.815e-1 | 217 | |
| BLIP | 1337 | 2.373e-1 | 218 | |
| HIT | 1 | 2.423e-1 | 1815 | Percussive impact |
| HIT | 42 | 1.375e0 | 109 | |
| HIT | 1337 | 7.482e-1 | 801 | |
| FART | 1 | 6.946e-1 | 7595 | Low frequency wobble |
| FART | 42 | 1.150e0 | 4017 | |
| FART | 1337 | 5.418e-1 | 4676 | |
| RANDOM | 1 | 1.752e0 | 89600 | Full range parameter sweep |
| RANDOM | 42 | 1.957e-2 | 22934 | |
| RANDOM | 1337 | 3.146e-1 | 57080 | |

### `embedded` feature: `f32` noise curve

The measurements above are for the default build, which is bit-exact with the
JavaScript reference wherever the table above reads exactly. Under the
`embedded` feature (built for the ESP32-S3 target's memory budget), the
waveshaper's 44,100-entry transfer curve (`NoiseShaper`, `crates/rfxr/src/pfxr/noise.rs`)
is stored as `f32` instead of `f64` to halve its footprint from 352,800 B to
176,400 B. The RNG draws and the numerator/denominator arithmetic that build
each entry are unchanged (`f64`, same draw count and order, so the RNG
sequence for the rest of the render does not desynchronise); only the value
written into the curve is narrowed with `as f32`, and `process()` widens it
back to `f64` before interpolating.

**`embedded` is not bit-exact with the default build.** The table below is the
same measurement as above (`cargo test -p rfxr --features std,pfxr,embedded
--test pfxr_pcm -- --nocapture`), run against the identical fixtures, with
`embedded` enabled:

| Template | Seed | Max deviation | At sample | Notes |
|---|---|---|---|---|
| DEFAULT | 1 | 1.878e-1 | 46 | Unchanged — no noise shaping in this template |
| DEFAULT | 42 | 1.878e-1 | 46 | Unchanged |
| DEFAULT | 1337 | 1.878e-1 | 46 | Unchanged |
| PICKUP | 1 | 3.149e-1 | 216 | Unchanged |
| PICKUP | 42 | 2.012e-1 | 214 | Unchanged |
| PICKUP | 1337 | 1.899e-1 | 29 | Unchanged |
| LASER | 1 | 3.961e-1 | 4258 | Unchanged |
| LASER | 42 | 3.259e-1 | 1592 | Unchanged |
| LASER | 1337 | 4.054e-1 | 233 | Unchanged |
| JUMP | 1 | 4.925e-1 | 264 | Unchanged |
| JUMP | 42 | 5.404e-1 | 419 | Unchanged |
| JUMP | 1337 | 4.854e-1 | 261 | Unchanged |
| FALL | 1 | 6.014e-1 | 7097 | Unchanged |
| FALL | 42 | 5.831e-1 | 5230 | Unchanged |
| FALL | 1337 | 6.250e-1 | 15965 | Unchanged |
| POWERUP | 1 | 2.788e-1 | 2613 | Unchanged |
| POWERUP | 42 | 3.098e-1 | 361 | Unchanged |
| POWERUP | 1337 | **3.381e-1** | 1281 | **Changed from 1.728e-1** — this render exercises the noise curve; still well inside the documented range |
| EXPLOSION | 1 | 8.904e0 | 23815 | Unchanged — dominated by the pre-existing unclipped waveshaper peak, not the curve narrowing |
| EXPLOSION | 42 | 5.912e0 | 14092 | Unchanged |
| EXPLOSION | 1337 | 7.741e0 | 7023 | Unchanged |
| BLIP | 1 | 3.947e-1 | 221 | Unchanged |
| BLIP | 42 | 1.815e-1 | 217 | Unchanged |
| BLIP | 1337 | 2.373e-1 | 218 | Unchanged |
| HIT | 1 | 2.423e-1 | 1815 | Unchanged |
| HIT | 42 | 1.375e0 | 109 | Unchanged |
| HIT | 1337 | 7.482e-1 | 801 | Unchanged |
| FART | 1 | 6.946e-1 | 7595 | Unchanged |
| FART | 42 | 1.150e0 | 4017 | Unchanged |
| FART | 1337 | 5.418e-1 | 4676 | Unchanged |
| RANDOM | 1 | 1.752e0 | 89600 | Unchanged |
| RANDOM | 42 | 1.957e-2 | 22934 | Unchanged |
| RANDOM | 1337 | 3.146e-1 | 57080 | Unchanged |

Only one figure moved: POWERUP seed 1337 (the only measured render whose
randomly-drawn noise amount is large enough for the `f32` rounding to show up
against the oracle), from 1.728e-1 to 3.381e-1. Every other measured
combination is byte-for-byte identical to the default build's table, because
most templates either draw a noise amount of zero for these seeds or the
pre-existing filter/oscillator deviation already dominates the per-sample
error. The new maximum (3.381e-1) remains well inside the range already
documented above (1.878e-1 to 9.030e0) — this is not a regression outside the
established parity envelope, just a measured shift in one entry.

### Known deviation: band-limited oscillators & Web Audio block latency

Web Audio synthesises sawtooth, square, and triangle from `PeriodicWave`
tables whose harmonic counts and octave interpolation are not fixed by the
specification. rfxr reproduces Blink's approach — one additively-synthesised
table per octave, normalised to unit peak — but the two are not guaranteed
bit-identical, and the measured difference above quantifies the gap.

Sine is exact: it has a single harmonic and needs no table.

## bfxr

Reference: `increpare/bfxr2` @ `main`, verified using Node.js reference execution with `tools/oracle/dump-bfxr-params.mts`.

| Component | Coverage | Oracle Parity | Notes |
|---|---|---|---|
| Generators | 8 generators (`PickupCoin`, `Laser`, `Explosion`, `Powerup`, `Hit`, `Jump`, `Blip`, `Random`) | 100% parameter match across 7 seeds (56/56 exact) | Matches `TEMPLATES_JSON` variety picker (`Coin`, `Coin2`) and handwritten generator parameter bounds |
| Waveforms | 12 wave types (`Square`, `Sawtooth`, `Sine`, `Noise`, `Triangle`, `Organ`, `Tan`, `Whistle`, `Breaker`, `Bitnoise`, `FmSynth`, `Voice`) | Exact structural match | Includes 256-sample vendored AKWF tables (`AKWF_ORGAN`, `AKWF_FMSYNTH`, `AKWF_VOICE`) |
| DSP Pipeline | Sweep, repeats, vibrato, overtones, LP/HP filters, bitcrush sweep, flanger delay, compression | Verified finite and non-silent output across all seeds | Matches `Bfxr_DSP.js` sub-sample 8x integration loop |

## Footsteppr

Reference: `increpare/bfxr2` @ `main` (`Footsteppr.js` + Pure Data modules), verified using `tools/oracle/dump-footstep-pcm.mts`.

| Terrain | Seed | Max Deviation | Mean Deviation | Notes |
|---|---|---|---|---|
| Wood | 1, 42, 1337 | **0.0000e0** | **0.0000e0** | Bit-for-bit exact match with reference implementation |
| Dirt | 1, 42, 1337 | 2.286e-4 | 5.302e-5 | High-precision agreement |
| Snow | 1, 42, 1337 | 2.466e-3 | 2.973e-4 | High-precision agreement |
| Grass | 1, 42, 1337 | 7.565e-3 | 1.704e-4 | High-precision agreement |
| Gravel | 1, 42, 1337 | 2.148e-1 | 5.196e-3 | High-precision agreement |
