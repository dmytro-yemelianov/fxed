//! Pure Data DSP node primitives for Footsteppr.

#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::unreadable_literal,
    clippy::similar_names,
    clippy::too_many_lines,
    clippy::excessive_precision,
    clippy::approx_constant,
    clippy::float_cmp,
    clippy::manual_range_contains
)]

use alloc::vec;
use alloc::vec::Vec;

use crate::core::Prng;

const COSTABLE_SIZE: usize = 2048;

fn cos_lookup(phase: f64) -> f64 {
    libm::cos(phase)
}

fn sigbp_qcos(f: f64) -> f64 {
    if f >= -(0.5 * core::f64::consts::PI) && f <= (0.5 * core::f64::consts::PI) {
        let g = f * f;
        ((g * g * g * (-1.0 / 720.0) + g * g * (1.0 / 24.0)) - g * 0.5) + 1.0
    } else {
        0.0
    }
}

/// Constant value signal buffer.
#[must_use]
pub fn pd_c(val: f32, len: usize) -> Vec<f32> {
    vec![val; len]
}

/// White noise generator (`[-1.0, 1.0]`) consuming `Prng`.
#[must_use]
pub fn pd_noise(rng: &mut Prng, len: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(len);
    for _ in 0..len {
        out.push((rng.next_unit_f64() * 2.0 - 1.0) as f32);
    }
    out
}

/// Cosine oscillator (`osc~`).
#[must_use]
pub fn pd_osc(freq_signal: &[f32], sample_rate: f32) -> Vec<f32> {
    let mut out = vec![0.0_f32; freq_signal.len()];
    let mut phase = 0.0_f64;
    let conv = (2.0 * core::f64::consts::PI) / f64::from(sample_rate);

    for (i, &f) in freq_signal.iter().enumerate() {
        phase += f64::from(f) * conv;
        while phase >= core::f64::consts::PI {
            phase -= 2.0 * core::f64::consts::PI;
        }
        while phase < -core::f64::consts::PI {
            phase += 2.0 * core::f64::consts::PI;
        }

        let index = ((phase + core::f64::consts::PI) / (2.0 * core::f64::consts::PI))
            * (COSTABLE_SIZE as f64);
        let idx1 = (index as usize) % COSTABLE_SIZE;
        let idx2 = (idx1 + 1) % COSTABLE_SIZE;
        let frac = index - (index as usize as f64);

        let f1 = cos_lookup(2.0 * core::f64::consts::PI * (idx1 as f64) / (COSTABLE_SIZE as f64));
        let f2 = cos_lookup(2.0 * core::f64::consts::PI * (idx2 as f64) / (COSTABLE_SIZE as f64));
        out[i] = (f1 + frac * (f2 - f1)) as f32;
    }

    out
}

/// 1-pole lowpass filter (`lop~`).
// The clamp is written out to mirror the branch order in Pd's `sigflop_perform`
// rather than folded into `f64::clamp`, so the arithmetic stays literally
// comparable to the reference implementation this engine is verified against.
#[allow(clippy::manual_clamp)]
#[must_use]
pub fn pd_lop(buffer: &[f32], filter_coeff_signal: &[f32], sample_rate: f32) -> Vec<f32> {
    let mut out = vec![0.0_f32; buffer.len()];
    if buffer.is_empty() {
        return out;
    }

    let conv = (2.0 * core::f64::consts::PI) / f64::from(sample_rate);
    let mut last = f64::from(buffer[0]);

    for i in 0..buffer.len() {
        let mut coef = f64::from(filter_coeff_signal[i]) * conv;
        if coef > 1.0 {
            coef = 1.0;
        }
        if coef < 0.0 {
            coef = 0.0;
        }
        last = coef * f64::from(buffer[i]) + (1.0 - coef) * last;
        out[i] = last as f32;
    }

    out
}

/// 1-pole highpass filter (`hip~`).
// See `pd_lop`: the explicit clamp mirrors Pd's `sighip_perform`.
#[allow(clippy::manual_clamp)]
#[must_use]
pub fn pd_hip(buffer: &[f32], filter_coeff_signal: &[f32], sample_rate: f32) -> Vec<f32> {
    let mut out = vec![0.0_f32; buffer.len()];
    if buffer.is_empty() {
        return out;
    }

    let conv = (2.0 * core::f64::consts::PI) / f64::from(sample_rate);
    let mut last = f64::from(buffer[0]);

    for i in 0..buffer.len() {
        let f = f64::from(filter_coeff_signal[i]);
        let mut coef = 1.0 - f * conv;
        if coef < 0.0 {
            coef = 0.0;
        } else if coef > 1.0 {
            coef = 1.0;
        }

        if coef < 1.0 {
            let normal = 0.5 * (1.0 + coef);
            let cur = f64::from(buffer[i]) + coef * last;
            out[i] = (normal * (cur - last)) as f32;
            last = cur;
        } else {
            out[i] = buffer[i];
        }
    }

    out
}

/// 2-pole bandpass filter (`bp~`).
#[must_use]
pub fn pd_bp(
    buffer: &[f32],
    center_freq_signal: &[f32],
    q_signal: &[f32],
    sample_rate: f32,
) -> Vec<f32> {
    let mut out = vec![0.0_f32; buffer.len()];
    if buffer.is_empty() {
        return out;
    }

    let mut last = f64::from(buffer[0]);
    let mut prev = f64::from(buffer[0]);

    for i in 0..buffer.len() {
        let mut f = f64::from(center_freq_signal[i]);
        let mut q = f64::from(q_signal[i]);
        if f < 0.001 {
            f = 10.0;
        }
        if q < 0.0 {
            q = 0.0;
        }

        let omega = f * (2.0 * core::f64::consts::PI) / f64::from(sample_rate);
        let oneminusr = if q < 0.001 { 1.0 } else { (omega / q).min(1.0) };

        let r = 1.0 - oneminusr;
        let coef1 = 2.0 * sigbp_qcos(omega) * r;
        let coef2 = -r * r;
        let gain = 2.0 * oneminusr * (oneminusr + r * omega);

        let input = f64::from(buffer[i]);
        let output = input + coef1 * last + coef2 * prev;
        out[i] = (gain * output) as f32;
        prev = last;
        last = output;
    }

    out
}

/// Voltage-controlled bandpass filter (`vcf~`).
#[must_use]
pub fn pd_vcf(
    buffer: &[f32],
    res_freq_signal: &[f32],
    q_signal: &[f32],
    sample_rate: f32,
) -> Vec<f32> {
    let mut out = vec![0.0_f32; buffer.len()];
    let conv = (2.0 * core::f64::consts::PI) / f64::from(sample_rate);
    let mut re = 0.0_f64;
    let mut im = 0.0_f64;

    for i in 0..buffer.len() {
        let q = f64::from(q_signal[i]);
        let qinv = if q > 0.0 { 1.0 / q } else { 0.0 };
        let ampcorrect = 2.0 - 2.0 / (q + 2.0);

        let mut cf = f64::from(res_freq_signal[i]) * conv;
        if cf < 0.0 {
            cf = 0.0;
        }

        let cfindx = cf * ((COSTABLE_SIZE as f64) / (2.0 * core::f64::consts::PI));
        let mut r = if qinv > 0.0 { 1.0 - cf * qinv } else { 0.0 };
        if r < 0.0 {
            r = 0.0;
        }
        let oneminusr = 1.0 - r;

        let tabindex = (cfindx as usize) % COSTABLE_SIZE;
        let frac = cfindx - (cfindx as usize as f64);

        let f1 =
            cos_lookup(2.0 * core::f64::consts::PI * (tabindex as f64) / (COSTABLE_SIZE as f64));
        let f2 = cos_lookup(
            2.0 * core::f64::consts::PI * ((tabindex + 1) as f64) / (COSTABLE_SIZE as f64),
        );
        let coefr = r * (f1 + frac * (f2 - f1));

        let tabindex_im = (tabindex + COSTABLE_SIZE - (COSTABLE_SIZE / 4)) % COSTABLE_SIZE;
        let f1_im =
            cos_lookup(2.0 * core::f64::consts::PI * (tabindex_im as f64) / (COSTABLE_SIZE as f64));
        let f2_im = cos_lookup(
            2.0 * core::f64::consts::PI * ((tabindex_im + 1) as f64) / (COSTABLE_SIZE as f64),
        );
        let coefi = r * (f1_im + frac * (f2_im - f1_im));

        let input_sample = f64::from(buffer[i]);
        let re2 = re;
        re = ampcorrect * oneminusr * input_sample + coefr * re2 - coefi * im;
        im = coefi * re2 + coefr * im;

        if libm::fabs(re) < 1e-10 {
            re = 0.0;
        }
        if libm::fabs(im) < 1e-10 {
            im = 0.0;
        }

        out[i] = re as f32;
    }

    out
}

/// Clip signal values to range `[min_signal[i], max_signal[i]]`.
#[must_use]
pub fn pd_clip(buffer: &[f32], min_signal: &[f32], max_signal: &[f32]) -> Vec<f32> {
    let mut out = vec![0.0_f32; buffer.len()];
    for i in 0..buffer.len() {
        out[i] = buffer[i].clamp(min_signal[i], max_signal[i]);
    }
    out
}

/// Multiply two signals sample-by-sample.
#[must_use]
pub fn pd_mul(a: &[f32], b: &[f32]) -> Vec<f32> {
    let len = a.len().min(b.len());
    let mut out = vec![0.0_f32; len];
    for i in 0..len {
        out[i] = a[i] * b[i];
    }
    out
}

/// Divide two signals sample-by-sample.
#[must_use]
pub fn pd_div(a: &[f32], b: &[f32]) -> Vec<f32> {
    let len = a.len().min(b.len());
    let mut out = vec![0.0_f32; len];
    for i in 0..len {
        let denom = b[i];
        out[i] = if libm::fabsf(denom) > 1e-9 {
            a[i] / denom
        } else {
            0.0
        };
    }
    out
}

/// Add two signals sample-by-sample.
#[must_use]
pub fn pd_add(a: &[f32], b: &[f32]) -> Vec<f32> {
    let len = a.len().min(b.len());
    let mut out = vec![0.0_f32; len];
    for i in 0..len {
        out[i] = a[i] + b[i];
    }
    out
}

/// Sum multiple signal buffers together.
#[must_use]
pub fn pd_polyadd(buffers: &[&[f32]]) -> Vec<f32> {
    if buffers.is_empty() {
        return Vec::new();
    }
    let len = buffers[0].len();
    let mut out = vec![0.0_f32; len];
    for buf in buffers {
        let b_len = buf.len().min(len);
        for i in 0..b_len {
            out[i] += buf[i];
        }
    }
    out
}

/// Elementwise square root.
#[must_use]
pub fn pd_sqrt(buffer: &[f32]) -> Vec<f32> {
    let mut out = vec![0.0_f32; buffer.len()];
    for i in 0..buffer.len() {
        let val = buffer[i];
        out[i] = if val > 0.0 { libm::sqrtf(val) } else { 0.0 };
    }
    out
}
