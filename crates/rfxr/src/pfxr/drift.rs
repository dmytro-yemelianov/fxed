//! Slow drift of a sound around a fixed base, for a notification you hear
//! many times a day.
//!
//! This is not [`mutate`](super::mutate) with a small `strength`. Mutation
//! perturbs about 3 of 21 continuous genes per call, because a mutation should
//! be a legible, nameable change. Drift takes a small step on *every*
//! continuous gene, so the whole sound breathes rather than one part of it
//! jumping.

use super::{FieldKind, Sound};

/// Normalised distance between two sounds, over the continuous genes only.
///
/// Each gene's difference is divided by its domain width before being squared,
/// so one unit of distance means the same thing whether the gene is a `0..1`
/// amount or a `0..4000` Hz frequency. That is what lets a single `leash`
/// number bound the walk. It is the same normalisation `web/genespace.js`
/// applies, so a leash radius is a radius in the gene space the Space view
/// draws.
///
/// Discrete genes are excluded because drift never moves them: counting
/// `waveForm` would make a sound one wave form away look distant and pull the
/// leash for nothing.
#[must_use]
pub fn distance(a: &Sound, b: &Sound) -> f64 {
    let mut sum = 0.0;
    let mut count = 0.0;

    for (index, field) in Sound::FIELDS.iter().enumerate() {
        if field.kind != FieldKind::Range {
            continue;
        }
        let span = field.max - field.min;
        debug_assert!(span > 0.0, "empty domain on {}", field.name);
        let delta = (a.get(index) - b.get(index)) / span;
        sum += delta * delta;
        count += 1.0;
    }

    if count == 0.0 {
        return 0.0;
    }
    libm::sqrt(sum / count)
}

use super::genome::{finalise, perturb};
use super::GENES;
use crate::core::Prng;

/// How far and how freely a sound wanders around its base.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DriftConfig {
    /// Elastic return toward the base, applied before the noise on every step.
    /// `0.0` is a free walk; `1.0` returns to the base every time. The default
    /// is what makes the walk wander rather than jitter.
    pub pull: f64,
    /// Multiplies every gene's sigma. A quarter of a mutation step by default —
    /// but applied to all 21 continuous genes rather than about 3 of them.
    pub strength: f64,
    /// Hard maximum [`distance`] from the base. Not a tendency: the walk is
    /// clamped to it.
    pub leash: f64,
}

impl Default for DriftConfig {
    fn default() -> Self {
        Self {
            pull: 0.15,
            strength: 0.25,
            leash: 0.12,
        }
    }
}

/// Most times the clamp may re-scale before giving up and returning to base.
///
/// Scaling toward the base and then quantising to each gene's `step` can leave
/// the result a hair outside the leash again, so one pass is not enough to
/// promise a bound. A handful of passes converges in practice; the fallback is
/// what makes the promise unconditional.
const CLAMP_PASSES: u8 = 8;

/// One step of a leashed walk: a variant near `previous`, guaranteed within
/// `cfg.leash` of `base`.
///
/// `previous` is untrusted — it comes from a state file — so every gene is
/// clamped into its domain, and a non-finite value is replaced by the field's
/// default, before it is used.
#[must_use]
pub fn drift(base: &Sound, previous: &Sound, cfg: &DriftConfig, rng: &mut Prng) -> Sound {
    let mut next = *previous;
    let mut sanitised = *previous;

    for (index, field) in Sound::FIELDS.iter().enumerate() {
        // `previous` is untrusted, so sanitise every gene the same way before
        // anything reads it — including the discrete ones, which are held
        // rather than perturbed.
        let raw = previous.get(index);
        let current = if raw.is_finite() {
            raw.clamp(field.min, field.max)
        } else {
            field.default
        };
        sanitised.set(index, current);

        if field.kind != FieldKind::Range {
            // Discrete genes hold at whatever they already were. Not reset to
            // the base: "never drifts" means "left alone", and silently
            // discarding a value a caller chose is a different promise.
            next.set(index, current);
            continue;
        }

        let anchor = base.get(index);
        // Elastic return first, then noise in the gene's own space, so a log
        // gene drifts multiplicatively exactly as it mutates.
        let pulled = anchor + (current - anchor) * (1.0 - cfg.pull);
        let span = field.max - field.min;
        let stepped = perturb(pulled, GENES[index].locus, span, cfg.strength, rng);
        next.set(index, finalise(stepped, field.min, field.max, field.step));
    }

    clamp_to_leash(base, &sanitised, &mut next, cfg.leash);
    next
}

/// Scale every gene proportionally: `x' = x · e^k`.
///
/// The deterministic counterpart to [`drift`]'s random step, for callers that
/// want a *deliberate* move rather than a perturbation. `factors` is one entry
/// per [`Sound::FIELDS`] entry, in the same order, in natural-log units — `k`
/// of `-0.35` leaves 70% of the value, `+0.35` gives 142%. A gene whose kind is
/// not [`FieldKind::Range`] is held, exactly as `drift` holds it.
///
/// **Proportional, and not through the gene's `Locus` — because neither
/// alternative survives contact with this genome.** Two were tried and
/// measured on a Pickup base:
///
/// - *A fraction of `max - min`.* Most genes sit near an edge of an enormous
///   range: `sustainTime` at 3.5% of its own, `decayTime` at 6.5%. A −0.35
///   offset asks for ten times the headroom that exists and pins both to zero,
///   producing a sound of literally zero samples.
/// - *A number of the gene's own sigmas.* `sustainTime` is `Linear` with a
///   sigma of 0.06, so one sigma moves it 0.12 — larger than the value itself,
///   which is 0.07. One step down zeroes it. Those sigmas are calibrated for
///   mutating across a whole population, not for nudging a small value.
///
/// A proportion has neither failure. It is also the perceptually honest unit
/// for sound: halving a frequency is an octave at 100 Hz and at 2000 Hz, and
/// halving a duration is "half as long" wherever it starts.
///
/// **What it cannot do: move a gene that is already zero.** `highPassCutoff`
/// is often 0, and no proportion of zero is anything else. That is a real
/// limit, not a rounding error — an axis mapped onto such a gene simply has no
/// effect on that base.
///
/// **Quantisation can still reach the floor.** A gene is rounded to its own
/// `step` afterwards, so a large enough downward scale lands on zero anyway:
/// `sustainTime` at 0.07 with a step of 0.01 quantises away below half a step.
/// This is a primitive and that is a legitimate place for a gene to be, so it
/// is not guarded here — a caller that needs the result to stay audible must
/// test the rendered sound, not trust this function at any magnitude.
#[must_use]
pub fn displace(sound: &Sound, factors: &[f64; Sound::FIELDS.len()]) -> Sound {
    let mut out = *sound;
    for (index, field) in Sound::FIELDS.iter().enumerate() {
        if field.kind != FieldKind::Range {
            continue;
        }
        let k = factors[index];
        if k == 0.0 {
            continue;
        }
        let x = sound.get(index);
        // Scale the magnitude and keep the sign: `pitchDelta` spans zero, and
        // a proportional change should not flip a falling sweep into a rising
        // one.
        let moved = libm::copysign(libm::fabs(x) * libm::exp(k), x);
        // Clamp rather than let `finalise` fold: folding an overshoot back
        // inward reverses the direction the caller asked for, which is right
        // for a random walk and wrong for a deliberate move.
        let clamped = moved.clamp(field.min, field.max);
        out.set(index, finalise(clamped, field.min, field.max, field.step));
    }
    out
}

/// Pull `sound` back onto the leash, preserving the direction it wandered.
fn clamp_to_leash(base: &Sound, previous: &Sound, sound: &mut Sound, leash: f64) {
    for _ in 0..CLAMP_PASSES {
        let d = distance(base, sound);
        if d <= leash {
            return;
        }
        let scale = leash / d;
        for (index, field) in Sound::FIELDS.iter().enumerate() {
            if field.kind != FieldKind::Range {
                continue;
            }
            let anchor = base.get(index);
            let moved = anchor + (sound.get(index) - anchor) * scale;
            sound.set(index, finalise(moved, field.min, field.max, field.step));
        }
    }

    // Quantisation kept it outside after every pass. Fall back to the sound we
    // came from, which a previous call already proved was inside the leash —
    // and only to the base if even that is outside, which happens when `leash`
    // is lowered between runs or the state file is corrupt.
    //
    // NOT the base unconditionally: measured over 3,000 steps, resetting to
    // base makes variation *peak* at `strength` 1.0 and fall away after it,
    // with 9.5% of steps landing exactly on the base sound at 1.0 and 52% at
    // 10.0. Someone raising `strength` for more variety would get less, and
    // half their notifications would be the unmodified original.
    let source = if distance(base, previous) <= leash {
        previous
    } else {
        base
    };
    for (index, field) in Sound::FIELDS.iter().enumerate() {
        if field.kind == FieldKind::Range {
            sound.set(index, source.get(index));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pfxr::{sound_from_template, Template};

    #[test]
    fn distance_is_zero_for_identical_sounds() {
        let a = sound_from_template(Template::Laser, 42);
        assert_eq!(distance(&a, &a), 0.0);
    }

    #[test]
    fn distance_is_symmetric_and_positive() {
        let a = sound_from_template(Template::Laser, 42);
        let mut b = a;
        b.frequency += 400.0;
        assert!(distance(&a, &b) > 0.0, "a difference must register");
        assert!(
            libm::fabs(distance(&a, &b) - distance(&b, &a)) < 1e-12,
            "distance must be symmetric"
        );
    }

    #[test]
    fn distance_is_normalised_so_one_full_span_is_the_same_everywhere() {
        // Moving any single gene across its whole domain must give the same
        // distance, whatever that gene's units are. Without normalisation a
        // 4000 Hz gene would swamp a 0..1 gene and `leash` would be
        // meaningless.
        let mut zeroed = sound_from_template(Template::Default, 1);
        zeroed.frequency = 0.0;
        zeroed.volume = 0.0;

        // Both variants differ from `zeroed` in exactly one gene, or this
        // compares two differences at once and proves nothing.
        let mut freq = zeroed;
        freq.frequency = 4000.0; // domain 0..4000
        let mut vol = zeroed;
        vol.volume = 1.0; // domain 0..1

        let d_freq = distance(&zeroed, &freq);
        let d_vol = distance(&zeroed, &vol);
        assert!(
            libm::fabs(d_freq - d_vol) < 1e-12,
            "a full-span move must cost the same on every gene: {d_freq} vs {d_vol}"
        );
    }

    #[test]
    fn distance_ignores_the_wave_form() {
        // waveForm is a discrete gene that drift never moves, so it must not
        // contribute — otherwise a sound one wave form away reads as distant
        // and the leash pulls it back for no reason.
        let a = sound_from_template(Template::Laser, 42);
        let mut b = a;
        b.wave_form = if a.wave_form == 0.0 { 2.0 } else { 0.0 };
        assert_eq!(distance(&a, &b), 0.0);
    }

    /// The headline guarantee. `pull = 0.0` removes the elastic return, so the
    /// hard clamp is the only thing keeping the walk in: if it is wrong, this
    /// fails. Ten thousand steps is far more than a year of notifications.
    #[test]
    fn the_leash_holds_over_a_very_long_walk() {
        let base = sound_from_template(Template::Pickup, 42);
        let cfg = DriftConfig {
            pull: 0.0,
            strength: 0.25,
            leash: 0.12,
        };
        let mut rng = Prng::new(7);
        let mut current = base;

        for step in 0..10_000 {
            current = drift(&base, &current, &cfg, &mut rng);
            let d = distance(&base, &current);
            assert!(
                d <= cfg.leash,
                "step {step}: distance {d} escaped the leash {}",
                cfg.leash
            );
        }
    }

    /// A leash implemented as "snap back to base" would pass the test above and
    /// be useless. The walk must actually wander.
    #[test]
    fn the_walk_actually_walks() {
        let base = sound_from_template(Template::Pickup, 42);
        let cfg = DriftConfig::default();
        let mut rng = Prng::new(11);
        let mut current = base;
        let mut total = 0.0;

        for _ in 0..200 {
            current = drift(&base, &current, &cfg, &mut rng);
            total += distance(&base, &current);
        }

        let mean = total / 200.0;
        assert!(
            mean > cfg.leash * 0.2,
            "mean distance {mean} is too close to zero — the walk is not moving"
        );
    }

    /// Every continuous gene must be reachable. Four pfxr genes were once
    /// frozen at their floors by a too-small sigma, and nothing noticed.
    #[test]
    fn every_continuous_gene_moves_at_some_point() {
        let base = sound_from_template(Template::Default, 3);
        let cfg = DriftConfig::default();
        let mut rng = Prng::new(23);
        let mut current = base;
        let mut moved = [false; 22];

        for _ in 0..200 {
            let next = drift(&base, &current, &cfg, &mut rng);
            for (index, field) in Sound::FIELDS.iter().enumerate() {
                if field.kind == FieldKind::Range && next.get(index) != current.get(index) {
                    moved[index] = true;
                }
            }
            current = next;
        }

        for (index, field) in Sound::FIELDS.iter().enumerate() {
            if field.kind == FieldKind::Range {
                assert!(moved[index], "{} never moved in 200 steps", field.name);
            }
        }
    }

    /// No gene may creep in one direction: net movement must be small next to
    /// total movement, or the sound walks off in a fixed direction until the
    /// leash stops it and then sits there.
    #[test]
    fn no_gene_drifts_in_one_direction() {
        let base = sound_from_template(Template::Default, 3);
        let cfg = DriftConfig {
            pull: 0.0,
            strength: 0.25,
            leash: 10.0,
        };
        let mut rng = Prng::new(29);
        let mut current = base;
        let mut net = [0.0; 22];
        let mut gross = [0.0; 22];

        for _ in 0..2_000 {
            let next = drift(&base, &current, &cfg, &mut rng);
            for index in 0..22 {
                let delta = next.get(index) - current.get(index);
                net[index] += delta;
                gross[index] += libm::fabs(delta);
            }
            current = next;
        }

        for (index, field) in Sound::FIELDS.iter().enumerate() {
            if field.kind != FieldKind::Range || gross[index] == 0.0 {
                continue;
            }
            let ratio = libm::fabs(net[index]) / gross[index];
            assert!(
                ratio < 0.25,
                "{} moved {ratio} of its total travel in one direction",
                field.name
            );
        }
    }

    #[test]
    fn the_wave_form_never_drifts() {
        let base = sound_from_template(Template::Laser, 42);
        let cfg = DriftConfig {
            pull: 0.0,
            strength: 5.0,
            leash: 10.0,
        };
        let mut rng = Prng::new(31);
        let mut current = base;

        for _ in 0..500 {
            current = drift(&base, &current, &cfg, &mut rng);
            assert_eq!(
                current.wave_form, base.wave_form,
                "the wave form is what makes a laser a laser"
            );
        }
    }

    /// A state file is untrusted input: it can be truncated, hand-edited, or
    /// restored from a backup of an older format. Non-finite and out-of-domain
    /// values must not propagate into the output.
    #[test]
    fn a_corrupt_previous_state_still_yields_a_usable_sound() {
        let base = sound_from_template(Template::Default, 1);
        let cfg = DriftConfig::default();

        for bad in [-30.0, 1e12, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut previous = base;
            previous.frequency = bad;
            previous.decay_time = bad;

            let mut rng = Prng::new(37);
            let next = drift(&base, &previous, &cfg, &mut rng);

            for (index, field) in Sound::FIELDS.iter().enumerate() {
                let value = next.get(index);
                assert!(
                    value.is_finite(),
                    "{} became {value} from a previous value of {bad}",
                    field.name
                );
                assert!(
                    value >= field.min && value <= field.max,
                    "{} left its domain: {value} not in {}..{}",
                    field.name,
                    field.min,
                    field.max
                );
            }
        }
    }

    #[test]
    fn drift_is_deterministic_for_a_given_seed() {
        let base = sound_from_template(Template::Hit, 5);
        let cfg = DriftConfig::default();
        let a = drift(&base, &base, &cfg, &mut Prng::new(41));
        let b = drift(&base, &base, &cfg, &mut Prng::new(41));
        assert_eq!(a, b);
    }

    /// A discrete gene must hold what it already was, not reset to the base
    /// on every step. No other test distinguishes the two: they all seed
    /// `previous` from `base`, so "never drifts" and "force-reset to base"
    /// look identical unless `previous` already disagrees with `base`.
    #[test]
    fn discrete_genes_hold_the_previous_value_not_the_base() {
        let base = sound_from_template(Template::Laser, 42);
        let mut previous = base;
        previous.wave_form = if base.wave_form == 0.0 { 2.0 } else { 0.0 };
        let cfg = DriftConfig::default();
        let mut rng = Prng::new(13);

        let next = drift(&base, &previous, &cfg, &mut rng);

        assert_eq!(
            next.wave_form, previous.wave_form,
            "a discrete gene must hold the previous value, not reset to the base"
        );
    }

    /// If `previous` is itself outside the leash — for example because the
    /// leash was lowered between runs, or a state file predates a stricter
    /// config — a single `drift` call must still land inside the current
    /// leash. This is the scenario the base-fallback exists for.
    #[test]
    fn the_leash_holds_even_when_previous_starts_outside_it() {
        let base = sound_from_template(Template::Default, 3);
        let wide_cfg = DriftConfig {
            pull: 0.0,
            strength: 4.0,
            leash: 10.0,
        };
        let mut rng = Prng::new(17);
        let mut far = base;
        for _ in 0..50 {
            far = drift(&base, &far, &wide_cfg, &mut rng);
        }
        assert!(
            distance(&base, &far) > 0.12,
            "expected 50 wide-open steps to land outside a tight leash: {}",
            distance(&base, &far)
        );

        // Now shrink the leash and take one step from that far-out `previous`.
        let tight_cfg = DriftConfig {
            pull: 0.0,
            strength: 0.25,
            leash: 0.12,
        };
        let next = drift(&base, &far, &tight_cfg, &mut rng);
        let d = distance(&base, &next);
        assert!(
            d <= tight_cfg.leash,
            "distance {d} escaped the leash {}",
            tight_cfg.leash
        );
    }

    #[test]
    fn displacing_by_zero_changes_nothing() {
        // Positive control. Without it, a `displace` that ignored its input
        // would pass every test below that only checks "something moved".
        let base = sound_from_template(Template::Pickup, 42);
        assert_eq!(displace(&base, &[0.0; 22]), base);
    }

    #[test]
    fn a_gene_keeps_the_proportion_it_was_asked_to_keep() {
        let base = sound_from_template(Template::Pickup, 42);
        for name in ["frequency", "volume", "lowPassCutoff"] {
            let index = Sound::FIELDS.iter().position(|f| f.name == name).unwrap();
            let field = Sound::FIELDS[index];
            let mut factors = [0.0; 22];
            factors[index] = -0.35;

            let expected = finalise(
                (base.get(index) * libm::exp(-0.35)).clamp(field.min, field.max),
                field.min,
                field.max,
                field.step,
            );
            assert!(
                (displace(&base, &factors).get(index) - expected).abs() < 1e-9,
                "{name}: expected {expected}"
            );
        }
    }

    #[test]
    fn the_genes_that_used_to_zero_now_survive() {
        // The bug this function exists in its current form for. A fraction of
        // range drove frequency to 0 Hz and sustainTime to 0 seconds; a sigma
        // of the gene's own locus did the same to sustainTime, whose sigma is
        // larger than its value. Two shipped contexts rendered zero samples
        // and no test noticed, because the distance between two silent sounds
        // is perfectly healthy.
        let base = sound_from_template(Template::Pickup, 42);
        for name in ["frequency", "sustainTime", "decayTime"] {
            let index = Sound::FIELDS.iter().position(|f| f.name == name).unwrap();
            let mut factors = [0.0; 22];
            factors[index] = -0.35;
            let landed = displace(&base, &factors).get(index);
            assert!(
                landed > 0.0,
                "{name} was driven to {landed}; a zero here makes no noise"
            );
        }
    }

    #[test]
    // Exactness is the claim: multiplying zero must leave it bit-for-bit zero,
    // so an epsilon here would weaken the test into passing on a near-miss.
    #[allow(clippy::float_cmp)]
    fn a_gene_already_at_zero_cannot_be_scaled() {
        // Stated rather than discovered later: no proportion of zero is
        // anything else, so an axis mapped onto such a gene has no effect on
        // this base. `highPassCutoff` is 0 on most templates.
        let base = sound_from_template(Template::Pickup, 42);
        let index = Sound::FIELDS
            .iter()
            .position(|f| f.name == "highPassCutoff")
            .unwrap();
        assert_eq!(base.get(index), 0.0, "the fixture must start at zero");
        let mut factors = [0.0; 22];
        factors[index] = 1.0;
        assert_eq!(displace(&base, &factors).get(index), 0.0);
    }

    #[test]
    fn a_signed_gene_keeps_its_sign() {
        // pitchDelta spans zero; scaling a falling sweep must not turn it into
        // a rising one.
        let base = sound_from_template(Template::Laser, 3);
        let index = Sound::FIELDS
            .iter()
            .position(|f| f.name == "pitchDelta")
            .unwrap();
        let before = base.get(index);
        if before == 0.0 {
            return; // nothing to keep the sign of on this fixture
        }
        let mut factors = [0.0; 22];
        factors[index] = 0.5;
        let after = displace(&base, &factors).get(index);
        assert_eq!(
            after.is_sign_negative(),
            before.is_sign_negative(),
            "sign flipped: {before} became {after}"
        );
        assert!(after.abs() > before.abs(), "a positive factor must grow it");
    }

    #[test]
    // Exactness is the claim: a discrete gene must come back untouched, and a
    // tolerance would hide a small change that is precisely what this forbids.
    #[allow(clippy::float_cmp)]
    fn discrete_genes_are_left_alone() {
        let base = sound_from_template(Template::Pickup, 42);
        let index = Sound::FIELDS
            .iter()
            .position(|f| f.kind != FieldKind::Range)
            .expect("at least one discrete gene");
        let mut factors = [0.0; 22];
        factors[index] = 5.0;
        assert_eq!(displace(&base, &factors).get(index), base.get(index));
    }

    #[test]
    fn displacement_is_deterministic() {
        let base = sound_from_template(Template::Laser, 3);
        let mut factors = [0.0; 22];
        factors[6] = -0.35;
        assert_eq!(displace(&base, &factors), displace(&base, &factors));
    }
}
