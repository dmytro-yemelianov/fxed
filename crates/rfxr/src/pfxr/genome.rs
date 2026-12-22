//! A genome for pfxr sounds: how each parameter varies under mutation.
//!
//! [`GENES`] is a table parallel to [`Sound::FIELDS`] — same length, same
//! order, same names. `FIELDS` says what a parameter *is* (its domain, its UI
//! step); `GENES` says how it *moves*. They are separate because `FIELDS`
//! mirrors pfxr's own `SOUND_SETTINGS` and is load-bearing for URL and JSON
//! interop, so it must not grow fields the original does not have.

#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

/// How a gene's value is perturbed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Locus {
    /// Perturb in the parameter's own units. `sigma` is a fraction of
    /// `max - min`, so it means the same thing across differently scaled genes.
    Linear {
        /// Perturbation size as a fraction of `max - min`.
        sigma: f64,
    },
    /// Perturb in `log(x + floor)` space, then map back. Defined at `x = 0` —
    /// several pfxr parameters have a minimum of zero, where a plain log scale
    /// is undefined — and asymptotically logarithmic once `x` exceeds `floor`.
    /// `sigma` is in natural-log units: 0.15 is roughly a 16% change.
    LogOffset {
        /// Offset added to `x` before taking the logarithm.
        floor: f64,
        /// Perturbation size in natural-log units.
        sigma: f64,
    },
    /// As [`Locus::LogOffset`], but for domains that span zero: the magnitude
    /// is perturbed in log space and the sign is handled separately.
    SignedLogOffset {
        /// Offset added to `|x|` before taking the logarithm.
        floor: f64,
        /// Perturbation size in natural-log units.
        sigma: f64,
    },
    /// A discrete choice over `0..count`. Structural: held during mutation
    /// unless explicitly enabled, so a mutated laser stays a laser.
    Choice {
        /// Number of distinct values, `0..count`.
        count: u8,
    },
}

/// One gene: the parameter it governs, and how that parameter moves.
#[derive(Clone, Copy, Debug)]
pub struct Gene {
    /// Must equal the [`Field::name`](super::Field::name) at the same index.
    pub name: &'static str,
    /// How this gene is perturbed.
    pub locus: Locus,
}

/// One entry per [`Sound::FIELDS`] entry, in the same order.
///
/// The sigma values are chosen for a roughly equal *perceived* step across
/// genes, not derived. They are expected to be adjusted by ear.
pub const GENES: [Gene; 22] = [
    Gene {
        name: "waveForm",
        locus: Locus::Choice { count: 4 },
    },
    Gene {
        name: "volume",
        locus: Locus::Linear { sigma: 0.08 },
    },
    Gene {
        name: "attackTime",
        locus: Locus::Linear { sigma: 0.06 },
    },
    Gene {
        name: "sustainTime",
        locus: Locus::Linear { sigma: 0.06 },
    },
    Gene {
        name: "sustainPunch",
        locus: Locus::Linear { sigma: 0.08 },
    },
    Gene {
        name: "decayTime",
        locus: Locus::Linear { sigma: 0.06 },
    },
    Gene {
        name: "frequency",
        locus: Locus::LogOffset {
            floor: 20.0,
            sigma: 0.15,
        },
    },
    Gene {
        name: "pitchDelta",
        locus: Locus::SignedLogOffset {
            floor: 20.0,
            sigma: 0.20,
        },
    },
    Gene {
        name: "pitchDuration",
        locus: Locus::Linear { sigma: 0.08 },
    },
    Gene {
        name: "pitchDelay",
        locus: Locus::Linear { sigma: 0.08 },
    },
    // floor 10, not 1: these, and phaserLfoFrequency below, have step = 1 and a
    // minimum of 0, and a one-sigma move at zero is floor * (e^sigma - 1). At
    // floor 1 that is 0.221, which quantises straight back to 0 — the gene
    // would be frozen wherever a template leaves it there, which is most of
    // them. A floor above 0.5 / (e^0.2 - 1) = 2.26 is required; 10 matches
    // noiseAmount and leaves headroom.
    Gene {
        name: "vibratoRate",
        locus: Locus::LogOffset {
            floor: 10.0,
            sigma: 0.20,
        },
    },
    Gene {
        name: "vibratoDepth",
        locus: Locus::LogOffset {
            floor: 10.0,
            sigma: 0.20,
        },
    },
    Gene {
        name: "tremoloRate",
        locus: Locus::LogOffset {
            floor: 10.0,
            sigma: 0.20,
        },
    },
    Gene {
        name: "tremoloDepth",
        locus: Locus::Linear { sigma: 0.08 },
    },
    Gene {
        name: "highPassCutoff",
        locus: Locus::LogOffset {
            floor: 20.0,
            sigma: 0.20,
        },
    },
    Gene {
        name: "highPassResonance",
        locus: Locus::Linear { sigma: 0.06 },
    },
    Gene {
        name: "lowPassCutoff",
        locus: Locus::LogOffset {
            floor: 20.0,
            sigma: 0.20,
        },
    },
    Gene {
        name: "lowPassResonance",
        locus: Locus::Linear { sigma: 0.06 },
    },
    Gene {
        name: "phaserBaseFrequency",
        locus: Locus::LogOffset {
            floor: 20.0,
            sigma: 0.20,
        },
    },
    // floor 10, not 1: same reasoning as vibratoRate/vibratoDepth/tremoloRate above.
    Gene {
        name: "phaserLfoFrequency",
        locus: Locus::LogOffset {
            floor: 10.0,
            sigma: 0.20,
        },
    },
    Gene {
        name: "phaserDepth",
        locus: Locus::LogOffset {
            floor: 20.0,
            sigma: 0.20,
        },
    },
    Gene {
        name: "noiseAmount",
        locus: Locus::LogOffset {
            floor: 10.0,
            sigma: 0.20,
        },
    },
];

use super::sound::Sound;
use crate::core::Prng;

/// How aggressively [`mutate`] varies a sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MutationConfig {
    /// Probability that each continuous gene is perturbed. The default 0.15
    /// moves about 3 of the 21 continuous genes per call — enough to hear,
    /// small enough that the sound stays recognisable. Valid range `0.0..=1.0`.
    pub gene_probability: f64,
    /// Multiplies every gene's sigma. 1.0 is the tuned default. Should be
    /// `> 0.0`; zero freezes every gene, negative is meaningless.
    pub strength: f64,
    /// Whether discrete genes may change. Off by default: a mutated laser
    /// should still be that laser, and the wave form is what decides that.
    pub mutate_structural: bool,
    /// Whether to force one gene to move when a pass would otherwise change
    /// nothing. On by default, because a call that changes nothing reads as a
    /// broken button: at `gene_probability` 0.15 over 21 continuous genes,
    /// `0.85^21` is about 3% of calls, and a selected gene's perturbation can
    /// still quantise back to where it started. Turn it off for an unbiased
    /// sampler — the guarantee slightly over-represents single-gene changes.
    pub guarantee_change: bool,
}

impl Default for MutationConfig {
    fn default() -> Self {
        Self {
            gene_probability: 0.15,
            strength: 1.0,
            mutate_structural: false,
            guarantee_change: true,
        }
    }
}

/// Return a mutated copy of `sound`, advancing `rng`.
///
/// Every call draws from `rng`, so successive calls differ. Passing a fresh
/// `Prng` seeded with the same value each time — which is what the previous
/// implementation did — replays one delta forever.
#[must_use]
pub fn mutate(sound: &Sound, rng: &mut Prng, cfg: &MutationConfig) -> Sound {
    let mut out = *sound;

    for (index, gene) in GENES.iter().enumerate() {
        let field = Sound::FIELDS[index];

        if let Locus::Choice { count } = gene.locus {
            if cfg.mutate_structural {
                out.set(index, pick_other_choice(sound.get(index), count, rng));
            }
            continue;
        }

        if !rng.boolean(cfg.gene_probability) {
            continue;
        }

        // A `Sound` can arrive from JSON with values outside its declared
        // domain — `Sound::set` does not validate — and `libm::log` of a
        // sufficiently negative value is NaN, which `finalise` would propagate
        // all the way out through the C-ABI. Clamp to the domain first: the
        // genome's bounds are the authority.
        let current = sound.get(index).clamp(field.min, field.max);

        let moved = perturb(
            current,
            gene.locus,
            field.max - field.min,
            cfg.strength,
            rng,
        );
        out.set(index, finalise(moved, field.min, field.max, field.step));
    }

    if cfg.guarantee_change && out == *sound {
        force_one_gene(sound, &mut out, rng, cfg);
    }

    out
}

/// Move a single continuous gene, for when a whole pass changed nothing.
///
/// Tries genes in a rotating order starting from a random offset, because one
/// attempt is not enough: a perturbation can quantise back to its starting
/// value, which is a second way for a call to come out as a no-op. Gives up
/// after a full lap rather than looping — leaving the sound unchanged is far
/// better than spinning.
fn force_one_gene(sound: &Sound, out: &mut Sound, rng: &mut Prng, cfg: &MutationConfig) {
    let start = rng.next_u32() as usize % GENES.len();

    for offset in 0..GENES.len() {
        let index = (start + offset) % GENES.len();
        let gene = GENES[index];
        if matches!(gene.locus, Locus::Choice { .. }) {
            continue;
        }

        let field = Sound::FIELDS[index];
        let current = sound.get(index).clamp(field.min, field.max);
        let moved = finalise(
            perturb(
                current,
                gene.locus,
                field.max - field.min,
                cfg.strength,
                rng,
            ),
            field.min,
            field.max,
            field.step,
        );

        // libm::fabs, not f64::abs: this crate is no_std, and the inherent
        // float methods only became available in core after our 1.75 MSRV.
        // Every other float operation in this file already goes through libm
        // for the same reason.
        if libm::fabs(moved - current) > f64::EPSILON {
            out.set(index, moved);
            return;
        }
    }
}

/// A zero-mean, symmetric, bounded perturbation with standard deviation
/// `sigma`.
///
/// The sum of three unit uniforms has variance `3/12`, so subtracting 1.5 gives
/// a zero-mean variable with standard deviation 0.5; scaling by `sigma / 0.5`
/// gives the requested spread. Bounded at 3 sigma, so no single mutation can
/// leap across a domain — a Gaussian occasionally would. It also needs no
/// transcendental: Box-Muller would cost a `log` and a `cos` per draw.
pub(super) fn bounded_noise(sigma: f64, rng: &mut Prng) -> f64 {
    let t = rng.next_unit_f64() + rng.next_unit_f64() + rng.next_unit_f64() - 1.5;
    sigma * t / 0.5
}

/// Perturb `x` in the space its locus defines. `span` is `max - min`, used only
/// by [`Locus::Linear`], whose sigma is a fraction of the domain width.
pub(super) fn perturb(x: f64, locus: Locus, span: f64, strength: f64, rng: &mut Prng) -> f64 {
    match locus {
        Locus::Linear { sigma } => x + bounded_noise(sigma * strength * span, rng),
        Locus::LogOffset { floor, sigma } => {
            let spread = sigma * strength;
            // Subtract spread^2 / 2 so the transform is median-preserving.
            // exp() of a zero-mean perturbation has expectation e^(spread^2/2),
            // which would push every log-scaled gene steadily outward — a
            // directional drift of exactly the kind this module removes.
            let moved = libm::log(x + floor) + bounded_noise(spread, rng) - spread * spread / 2.0;
            libm::exp(moved) - floor
        }
        Locus::SignedLogOffset { floor, sigma } => {
            let spread = sigma * strength;
            let magnitude = libm::fabs(x);
            // Same median-preserving correction as LogOffset, above.
            let moved =
                libm::log(magnitude + floor) + bounded_noise(spread, rng) - spread * spread / 2.0;
            let new_magnitude = libm::exp(moved) - floor;

            // Below the floor the parameter is effectively off and its sign
            // carries no meaning, so choose one. Preserving the sign of a value
            // at or near zero would mean a sound whose pitchDelta is 0 — which
            // is most templates — could only ever slide one way.
            let negative = if magnitude < floor {
                rng.boolean(0.5)
            } else {
                x < 0.0
            };
            if negative {
                -new_magnitude
            } else {
                new_magnitude
            }
        }
        Locus::Choice { .. } => x,
    }
}

/// Bring a perturbed value back into `[min, max]`, then onto the UI grid.
///
/// Reflects rather than clamps: `clamp` makes both bounds absorbing states, and
/// a random walk under it collapses onto them. Measured on the previous
/// implementation, `decayTime` reached 0 and never left.
pub(super) fn finalise(mut x: f64, min: f64, max: f64, step: f64) -> f64 {
    debug_assert!(max > min, "empty domain {min}..{max}");

    // Triangle-wave fold over period `2 * span`, rather than an iterated
    // reflect-and-check loop: a bounded number of iterations always has an
    // input large enough to exhaust them, and a loop that gives up and falls
    // through to the trailing clamp turns into exactly the absorbing bound
    // this function exists to avoid. The fold is O(1) and correct for any
    // input, however many domain widths out.
    let span = max - min;
    let offset = x - min;
    let period = 2.0 * span;
    let mut wrapped = libm::fmod(offset, period);
    if wrapped < 0.0 {
        wrapped += period;
    }
    x = min
        + if wrapped > span {
            period - wrapped
        } else {
            wrapped
        };

    if step > 0.0 {
        x = libm::round(x / step) * step;
    }

    // Quantisation can overshoot a bound by a fraction of a step, because steps
    // such as 0.1 have no exact binary representation. Clamping is safe here: it
    // corrects a sub-step overshoot rather than attracting a random walk.
    x.clamp(min, max)
}

/// Pick a different member of `0..count`. Never returns `current`.
fn pick_other_choice(current: f64, count: u8, rng: &mut Prng) -> f64 {
    debug_assert!(count >= 2, "a choice needs at least two values");
    let count = u32::from(count);
    let current = current as u32 % count;
    let offset = 1 + rng.next_u32() % (count - 1);
    f64::from((current + offset) % count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::Prng;

    /// The noise must be symmetric and bounded. Symmetric because a biased
    /// noise source makes every gene drift in one direction, which is the
    /// defect this module replaces. Bounded because an unbounded draw
    /// occasionally leaps across a whole domain.
    #[test]
    fn bounded_noise_is_symmetric_and_bounded() {
        let mut rng = Prng::new(7);
        let sigma = 0.25;
        let n = 20_000;
        let mut sum = 0.0;
        let mut sum_abs = 0.0;
        let mut worst = 0.0f64;

        for _ in 0..n {
            let d = bounded_noise(sigma, &mut rng);
            sum += d;
            sum_abs += libm::fabs(d);
            worst = worst.max(libm::fabs(d));
        }

        let mean = sum / f64::from(n);
        let mean_abs = sum_abs / f64::from(n);
        assert!(
            libm::fabs(mean) < 0.05 * mean_abs,
            "noise is biased: mean {mean}, mean_abs {mean_abs}"
        );
        assert!(
            worst <= 3.0 * sigma + 1e-12,
            "noise exceeded 3 sigma: {worst}"
        );
        assert!(
            worst > 2.0 * sigma,
            "noise never approached its bound: {worst}"
        );
    }

    /// Reflection, not clamping. Clamping makes a bound an absorbing state: a
    /// value that reaches it can never leave, because the only deltas that
    /// survive point back at it.
    #[test]
    fn finalise_reflects_instead_of_clamping() {
        // 0.3 above the top of 0..2 reflects to 0.3 below it.
        assert!((finalise(2.3, 0.0, 2.0, 0.01) - 1.7).abs() < 1e-9);
        // 0.3 below the bottom reflects to 0.3 above it.
        assert!((finalise(-0.3, 0.0, 2.0, 0.01) - 0.3).abs() < 1e-9);
        // Interior values are untouched apart from quantisation.
        assert!((finalise(1.0, 0.0, 2.0, 0.01) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn finalise_folds_arbitrarily_far_overshoot() {
        // 40000 is ten domain widths above 0..4000: an even number of reflections,
        // so it folds back to 0, not to the 4000 bound. The previous bounded loop
        // gave up after eight iterations and clamped, turning a fold into exactly
        // the absorbing bound this module exists to avoid.
        assert!((finalise(40_000.0, 0.0, 4000.0, 1.0) - 0.0).abs() < 1e-9);
        assert!((finalise(-40_000.0, 0.0, 4000.0, 1.0) - 0.0).abs() < 1e-9);
        // And an odd number of widths folds to the far end.
        assert!((finalise(6000.0, 0.0, 4000.0, 1.0) - 2000.0).abs() < 1e-9);
    }

    #[test]
    fn finalise_quantises_and_stays_in_range() {
        // Rounds to the grid.
        assert!((finalise(0.567, 0.0, 1.0, 0.01) - 0.57).abs() < 1e-9);
        assert!((finalise(1234.6, 0.0, 4000.0, 1.0) - 1235.0).abs() < 1e-9);
        // Quantisation must never leave the domain, even for steps such as 0.1
        // that have no exact binary representation.
        for raw in [-0.04_f64, 0.0, 4000.04, 3999.99] {
            let v = finalise(raw, 0.0, 4000.0, 0.1);
            assert!(
                (0.0..=4000.0).contains(&v),
                "{raw} finalised out of range: {v}"
            );
        }
    }

    /// A magnitude-only scale would lose the sign of a signed parameter, and a
    /// parameter sitting at zero would only ever move one way — the same
    /// directional bias this module exists to remove.
    #[test]
    fn signed_locus_can_leave_zero_in_either_direction() {
        let locus = Locus::SignedLogOffset {
            floor: 20.0,
            sigma: 0.2,
        };
        let mut negatives = 0;
        let mut positives = 0;

        for seed in 0..400 {
            let mut rng = Prng::new(seed);
            let v = perturb(0.0, locus, 8000.0, 1.0, &mut rng);
            if v < 0.0 {
                negatives += 1;
            } else if v > 0.0 {
                positives += 1;
            }
        }

        assert!(
            negatives > 100,
            "never went negative from zero: {negatives}"
        );
        assert!(
            positives > 100,
            "never went positive from zero: {positives}"
        );
    }

    /// Well away from zero the sign is meaningful and must be preserved.
    #[test]
    fn signed_locus_keeps_sign_away_from_zero() {
        let locus = Locus::SignedLogOffset {
            floor: 20.0,
            sigma: 0.2,
        };
        for seed in 0..200 {
            let mut rng = Prng::new(seed);
            assert!(perturb(-2000.0, locus, 8000.0, 1.0, &mut rng) < 0.0);
            let mut rng = Prng::new(seed);
            assert!(perturb(2000.0, locus, 8000.0, 1.0, &mut rng) > 0.0);
        }
    }

    /// A log scale moves by ratio, so the absolute step grows with the value.
    /// This is the property that makes frequency mutation musical.
    #[test]
    fn log_locus_steps_proportionally() {
        let locus = Locus::LogOffset {
            floor: 20.0,
            sigma: 0.2,
        };
        let mean_abs_at = |x: f64| {
            let mut rng = Prng::new(99);
            let mut sum = 0.0;
            for _ in 0..2000 {
                sum += libm::fabs(perturb(x, locus, 4000.0, 1.0, &mut rng) - x);
            }
            sum / 2000.0
        };

        let low = mean_abs_at(100.0);
        let high = mean_abs_at(2000.0);
        assert!(
            high > 5.0 * low,
            "step did not scale with value: {low} vs {high}"
        );
    }

    #[test]
    fn log_locus_does_not_drift_outward() {
        // exp() of a zero-mean perturbation is biased outward unless corrected.
        let locus = Locus::LogOffset {
            floor: 20.0,
            sigma: 0.2,
        };
        let start = 1000.0;
        let mut rng = Prng::new(4242);
        let mut sum = 0.0;
        let mut sum_abs = 0.0;
        let n = 20_000;
        for _ in 0..n {
            let delta = perturb(start, locus, 4000.0, 1.0, &mut rng) - start;
            sum += delta;
            sum_abs += libm::fabs(delta);
        }
        let mean = sum / f64::from(n);
        let mean_abs = sum_abs / f64::from(n);
        assert!(
            libm::fabs(mean) < 0.05 * mean_abs,
            "log locus drifts: mean {mean}, mean absolute {mean_abs}"
        );
    }

    /// Re-picking the current value would make a "structural mutation" a no-op
    /// a quarter of the time.
    #[test]
    fn choice_never_repicks_the_current_value() {
        let mut rng = Prng::new(3);
        for current in 0..4 {
            for _ in 0..200 {
                let picked = pick_other_choice(f64::from(current), 4, &mut rng);
                assert!((0.0..4.0).contains(&picked));
                assert!(
                    (picked - f64::from(current)).abs() > 0.5,
                    "re-picked {current}"
                );
            }
        }
    }

    #[test]
    fn linear_locus_scales_with_span_and_strength() {
        let locus = Locus::Linear { sigma: 0.1 };
        let mean_abs = |span: f64, strength: f64| {
            let mut rng = Prng::new(5);
            let mut sum = 0.0;
            for _ in 0..2000 {
                sum += libm::fabs(perturb(0.0, locus, span, strength, &mut rng));
            }
            sum / 2000.0
        };

        // sigma is a fraction of the domain width, so ten times the span is ten
        // times the step.
        let narrow = mean_abs(1.0, 1.0);
        let wide = mean_abs(10.0, 1.0);
        assert!(wide > 8.0 * narrow, "span ignored: {narrow} vs {wide}");

        // strength multiplies sigma.
        let strong = mean_abs(1.0, 3.0);
        assert!(
            strong > 2.5 * narrow,
            "strength ignored: {narrow} vs {strong}"
        );
    }

    #[test]
    fn choice_locus_is_left_to_pick_other_choice() {
        let mut rng = Prng::new(9);
        // perturb must not move a discrete gene; picking a different value is
        // pick_other_choice's job, called only when structural mutation is enabled.
        for value in [0.0, 1.0, 2.0, 3.0] {
            assert!(
                (perturb(value, Locus::Choice { count: 4 }, 3.0, 1.0, &mut rng) - value).abs()
                    < f64::EPSILON
            );
        }
    }
}
